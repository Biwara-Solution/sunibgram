package threadpollrepo

import (
	"context"
	"encoding/json"
	"errors"
	"fmt"
	"strconv"
	"strings"
	"time"

	"gorm.io/gorm"
	"gorm.io/gorm/clause"

	threadpollmodel "github.com/sunibgram/domain/model/thread_poll"
	threadpollrepoiface "github.com/sunibgram/domain/repository/thread_poll"
	"github.com/sunibgram/infrastructure/cache"
	infrarepoShared "github.com/sunibgram/infrastructure/repository/_shared"
)

const (
	pollBodyTTL = time.Hour
	pollVoteTTL = 5 * time.Minute
)

type ThreadPollRepository struct {
	writeDB *gorm.DB
	readDB  *gorm.DB
	cache   *cache.Cache
}

func NewThreadPollRepository(writeDB, readDB *gorm.DB, c ...*cache.Cache) threadpollrepoiface.IThreadPollRepository {
	var redisCache *cache.Cache
	if len(c) > 0 {
		redisCache = c[0]
	}
	return &ThreadPollRepository{writeDB: writeDB, readDB: readDB, cache: redisCache}
}

func pollThreadKey(threadID uint) string {
	return fmt.Sprintf("poll:thread:%d", threadID)
}

func PollUserVoteKey(pollID, userID uint) string {
	return fmt.Sprintf("poll:%d:user:%d", pollID, userID)
}

func (r *ThreadPollRepository) FindByThreadID(threadID uint) (*threadpollmodel.ThreadPoll, error) {
	ctx := context.Background()
	if r.cache != nil {
		var cached threadpollmodel.ThreadPoll
		if err := r.cache.Get(ctx, pollThreadKey(threadID), &cached); err == nil && cached.PollID != 0 {
			return &cached, nil
		}
	}
	var poll threadpollmodel.ThreadPoll
	if err := r.readDB.
		Preload("Options", func(db *gorm.DB) *gorm.DB { return db.Order("position ASC") }).
		Where("thread_id = ?", threadID).
		First(&poll).Error; err != nil {
		return nil, err
	}
	if r.cache != nil {
		_ = r.cache.Fill(ctx, pollThreadKey(threadID), poll, pollBodyTTL)
	}
	return &poll, nil
}

func (r *ThreadPollRepository) FindByThreadIDs(threadIDs []uint) (map[uint]*threadpollmodel.ThreadPoll, error) {
	result := make(map[uint]*threadpollmodel.ThreadPoll)
	if len(threadIDs) == 0 {
		return result, nil
	}
	ctx := context.Background()
	missing := make([]uint, 0, len(threadIDs))
	if r.cache != nil {
		keys := make([]string, len(threadIDs))
		keyToID := make(map[string]uint, len(threadIDs))
		for i, id := range threadIDs {
			k := pollThreadKey(id)
			keys[i] = k
			keyToID[k] = id
		}
		hits, _ := r.cache.MGet(ctx, keys)
		for _, id := range threadIDs {
			if raw, ok := hits[pollThreadKey(id)]; ok {
				var cached threadpollmodel.ThreadPoll
				if json.Unmarshal(raw, &cached) == nil {
					if cached.PollID != 0 {
						result[id] = &cached
					}
					continue
				}
			}
			missing = append(missing, id)
		}
	} else {
		missing = threadIDs
	}
	if len(missing) == 0 {
		return result, nil
	}

	// Single query: poll rows with their options preloaded (ordered), instead of
	// a second SELECT on poll options plus a manual attach loop.
	var polls []threadpollmodel.ThreadPoll
	if err := r.readDB.
		Preload("Options", func(db *gorm.DB) *gorm.DB { return db.Order("position ASC") }).
		Where("thread_id IN ?", missing).
		Find(&polls).Error; err != nil {
		return nil, err
	}
	// Most posts have no poll. An empty poll in the cache says so.
	entries := make(map[string]any, len(missing))
	for _, id := range missing {
		entries[pollThreadKey(id)] = threadpollmodel.ThreadPoll{ThreadID: id}
	}
	for i := range polls {
		p := &polls[i]
		result[p.ThreadID] = p
		entries[pollThreadKey(p.ThreadID)] = *p
	}
	if r.cache != nil {
		_ = r.cache.FillMany(ctx, entries, pollBodyTTL)
	}
	return result, nil
}

func (r *ThreadPollRepository) FindUserVotes(userID uint, pollIDs []uint) (map[uint]uint, error) {
	result := make(map[uint]uint)
	if len(pollIDs) == 0 || userID == 0 {
		return result, nil
	}
	ctx := context.Background()
	missing := make([]uint, 0, len(pollIDs))
	if r.cache != nil {
		keys := make([]string, len(pollIDs))
		for i, pid := range pollIDs {
			keys[i] = PollUserVoteKey(pid, userID)
		}
		hits, _ := r.cache.MGet(ctx, keys)
		for _, pid := range pollIDs {
			if raw, ok := hits[PollUserVoteKey(pid, userID)]; ok {
				var optID uint
				if json.Unmarshal(raw, &optID) == nil {
					if optID != 0 {
						result[pid] = optID
					}
					continue
				}
			}
			missing = append(missing, pid)
		}
	} else {
		missing = pollIDs
	}
	if len(missing) == 0 {
		return result, nil
	}

	var votes []threadpollmodel.ThreadPollVote
	if err := r.readDB.
		Where("user_id = ? AND poll_id IN ?", userID, missing).
		Find(&votes).Error; err != nil {
		return nil, err
	}
	hit := make(map[uint]uint, len(votes))
	for _, v := range votes {
		hit[v.PollID] = v.OptionID
		result[v.PollID] = v.OptionID
	}
	if r.cache != nil {
		entries := make(map[string]any, len(missing))
		for _, pid := range missing {
			entries[PollUserVoteKey(pid, userID)] = hit[pid] // 0 if no vote — cache miss-marker
		}
		if err := r.cache.FillMany(ctx, entries, pollVoteTTL); err == nil {
			// Tag registry has no batch API; register per-key so invalidation works.
			for _, pid := range missing {
				r.cache.RegisterCacheKey(ctx, infrarepoShared.PollUserVotesTag(pid), PollUserVoteKey(pid, userID))
			}
		}
	}
	return result, nil
}

func (r *ThreadPollRepository) FindOptionByID(optionID uint) (*threadpollmodel.ThreadPollOption, error) {
	var opt threadpollmodel.ThreadPollOption
	if err := r.readDB.Where("option_id = ?", optionID).First(&opt).Error; err != nil {
		return nil, err
	}
	return &opt, nil
}

// CastVote inserts a new vote or switches an existing vote to a different option.
// Atomic: option vote_counts shift via gorm.Expr; poll total_votes only increments on first vote.
func (r *ThreadPollRepository) CastVote(pollID, threadID, optionID, userID uint) error {
	if err := r.writeDB.Transaction(func(tx *gorm.DB) error {
		// One vote at a time per poll. Otherwise two quick changes both take the old choice away.
		if err := tx.Clauses(clause.Locking{Strength: "UPDATE"}).Select("poll_id").First(&threadpollmodel.ThreadPoll{}, pollID).Error; err != nil {
			return err
		}
		var existing threadpollmodel.ThreadPollVote
		err := tx.Where("poll_id = ? AND user_id = ?", pollID, userID).First(&existing).Error
		if err != nil && !errors.Is(err, gorm.ErrRecordNotFound) {
			return err
		}
		if err == nil {
			if existing.OptionID == optionID {
				return nil
			}
			if err := tx.Model(&threadpollmodel.ThreadPollOption{}).
				Where("option_id = ?", existing.OptionID).
				UpdateColumn("vote_count", gorm.Expr("GREATEST(vote_count - 1, 0)")).Error; err != nil {
				return err
			}
			if err := tx.Model(&threadpollmodel.ThreadPollOption{}).
				Where("option_id = ?", optionID).
				UpdateColumn("vote_count", gorm.Expr("vote_count + 1")).Error; err != nil {
				return err
			}
			return tx.Model(&threadpollmodel.ThreadPollVote{}).
				Where("vote_id = ?", existing.VoteID).
				Updates(map[string]any{"option_id": optionID}).Error
		}
		if err := tx.Create(&threadpollmodel.ThreadPollVote{PollID: pollID, OptionID: optionID, UserID: userID}).Error; err != nil {
			return err
		}
		if err := tx.Model(&threadpollmodel.ThreadPollOption{}).
			Where("option_id = ?", optionID).
			UpdateColumn("vote_count", gorm.Expr("vote_count + 1")).Error; err != nil {
			return err
		}
		return tx.Model(&threadpollmodel.ThreadPoll{}).
			Where("poll_id = ?", pollID).
			UpdateColumn("total_votes", gorm.Expr("total_votes + 1")).Error
	}); err != nil {
		return err
	}
	if r.cache != nil {
		ctx := context.Background()
		if threadID != 0 {
			_ = r.cache.Forget(ctx, pollThreadKey(threadID))
		}
		key := PollUserVoteKey(pollID, userID)
		if err := r.cache.Fill(ctx, key, optionID, pollVoteTTL); err == nil {
			r.cache.RegisterCacheKey(ctx, infrarepoShared.PollUserVotesTag(pollID), key)
		}
	}
	return nil
}

// parsePollIDFromKey unused helper kept for future debug; intentionally simple.
func parsePollIDFromKey(key string) (uint, error) {
	parts := strings.Split(key, ":")
	if len(parts) < 2 {
		return 0, errors.New("invalid key")
	}
	v, err := strconv.ParseUint(parts[1], 10, 64)
	return uint(v), err
}
