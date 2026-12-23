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
	threadrepo "github.com/sunibgram/infrastructure/repository/thread"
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

func pollUserVotePattern(pollID uint) string {
	return fmt.Sprintf("poll:%d:user:*", pollID)
}

func (r *ThreadPollRepository) Create(poll *threadpollmodel.ThreadPoll, options []threadpollmodel.ThreadPollOption) error {
	if err := r.writeDB.Transaction(func(tx *gorm.DB) error {
		if err := tx.Create(poll).Error; err != nil {
			return err
		}
		for i := range options {
			options[i].PollID = poll.PollID
		}
		if err := tx.Create(&options).Error; err != nil {
			return err
		}
		poll.Options = options
		return nil
	}); err != nil {
		return err
	}
	if r.cache != nil {
		ctx := context.Background()
		_ = r.cache.Delete(ctx, pollThreadKey(poll.ThreadID), threadrepo.ThreadKey(poll.ThreadID))
	}
	return nil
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
		_ = r.cache.Set(ctx, pollThreadKey(threadID), poll, pollBodyTTL)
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
		_ = r.cache.MSet(ctx, entries, pollBodyTTL)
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
		if err := r.cache.MSet(ctx, entries, pollVoteTTL); err == nil {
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
		vote := threadpollmodel.ThreadPollVote{PollID: pollID, OptionID: optionID, UserID: userID}
		res := tx.Clauses(clause.OnConflict{
			Columns:   []clause.Column{{Name: "poll_id"}, {Name: "user_id"}},
			DoNothing: true,
		}).Create(&vote)
		if res.Error != nil {
			return res.Error
		}
		if res.RowsAffected == 0 {
			return r.switchVote(tx, pollID, optionID, userID)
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
			_ = r.cache.Delete(ctx, pollThreadKey(threadID))
		}
		key := PollUserVoteKey(pollID, userID)
		if err := r.cache.Set(ctx, key, optionID, pollVoteTTL); err == nil {
			r.cache.RegisterCacheKey(ctx, infrarepoShared.PollUserVotesTag(pollID), key)
		}
	}
	return nil
}

func (r *ThreadPollRepository) switchVote(tx *gorm.DB, pollID, optionID, userID uint) error {
	var existing threadpollmodel.ThreadPollVote
	if err := tx.Where("poll_id = ? AND user_id = ?", pollID, userID).First(&existing).Error; err != nil {
		return err
	}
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

func (r *ThreadPollRepository) DeleteByThreadID(threadID uint) ([]threadpollmodel.ThreadPollOption, error) {
	var poll threadpollmodel.ThreadPoll
	if err := r.readDB.Where("thread_id = ?", threadID).First(&poll).Error; err != nil {
		if errors.Is(err, gorm.ErrRecordNotFound) {
			return nil, nil
		}
		return nil, err
	}
	var options []threadpollmodel.ThreadPollOption
	if err := r.readDB.Where("poll_id = ?", poll.PollID).Find(&options).Error; err != nil {
		return nil, err
	}
	if err := r.writeDB.Transaction(func(tx *gorm.DB) error {
		if err := tx.Where("poll_id = ?", poll.PollID).Delete(&threadpollmodel.ThreadPollVote{}).Error; err != nil {
			return err
		}
		if err := tx.Where("poll_id = ?", poll.PollID).Delete(&threadpollmodel.ThreadPollOption{}).Error; err != nil {
			return err
		}
		return tx.Where("poll_id = ?", poll.PollID).Delete(&threadpollmodel.ThreadPoll{}).Error
	}); err != nil {
		return nil, err
	}
	if r.cache != nil {
		ctx := context.Background()
		_ = r.cache.Delete(ctx, pollThreadKey(threadID))
		_ = r.cache.InvalidateTag(ctx, infrarepoShared.PollUserVotesTag(poll.PollID))
	}
	return options, nil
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
