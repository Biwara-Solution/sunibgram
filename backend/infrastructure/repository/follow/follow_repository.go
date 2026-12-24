package followrepo

import (
	"context"
	"errors"
	"fmt"
	"strings"
	"time"

	"gorm.io/gorm"
	"gorm.io/gorm/clause"

	exploremodel "github.com/sunibgram/domain/model/explore"
	usermodel "github.com/sunibgram/domain/model/user"
	userrelationshipmodel "github.com/sunibgram/domain/model/user_relationship"
	userstatmodel "github.com/sunibgram/domain/model/user_stat"
	followrepoiface "github.com/sunibgram/domain/repository/follow"
	"github.com/sunibgram/infrastructure/cache"
	infrarepoShared "github.com/sunibgram/infrastructure/repository/_shared"
	explorerepo "github.com/sunibgram/infrastructure/repository/explore"
	threadrepo "github.com/sunibgram/infrastructure/repository/thread"
)

type followRepository struct {
	writeDB *gorm.DB
	readDB  *gorm.DB
	cache   *cache.Cache
	ttl     time.Duration
}

const followingSetTTL = 5 * time.Minute

func NewFollowRepository(writeDB, readDB *gorm.DB, c *cache.Cache) followrepoiface.IFollowRepository {
	return &followRepository{
		writeDB: writeDB,
		readDB:  readDB,
		cache:   c,
		ttl:     cache.DefaultTTL,
	}
}

func userStatKey(userID uint) string {
	return fmt.Sprintf("user:stat:%d", userID)
}

func followListKey(userID uint, listType string, page, limit int) string {
	return fmt.Sprintf("follows:user:%d:%s:page:%d:limit:%d", userID, listType, page, limit)
}

func followExistsKey(followerID, followingID uint) string {
	return fmt.Sprintf("follow:exists:%d:%d", followerID, followingID)
}

func userFollowingKey(userID uint) string {
	return fmt.Sprintf("user:following:%d", userID)
}

func userFollowingSetKey(userID uint) string {
	return fmt.Sprintf("user:following:set:%d", userID)
}

func mutualSearchKey(viewerID uint, query string, limit int) string {
	return fmt.Sprintf("trending:mutual-search:%d:q:%s:limit:%d", viewerID, query, limit)
}

func mutualPairKey(a, b uint) string {
	lo, hi := a, b
	if lo > hi {
		lo, hi = hi, lo
	}
	return fmt.Sprintf("follow:mutual:%d:%d", lo, hi)
}

const (
	mutualSearchTTL = 5 * time.Minute
	mutualPairTTL   = 1 * time.Hour
)

func (r *followRepository) Follow(followerID, followingID uint) error {
	return r.follow(followerID, followingID, false)
}

func (r *followRepository) follow(followerID, followingID uint, mustHaveAsked bool) error {
	if followerID == followingID {
		return errors.New("cannot follow yourself")
	}

	if err := r.writeDB.Transaction(func(tx *gorm.DB) error {
		asked, err := takeRequest(tx, followerID, followingID)
		if err != nil {
			return err
		}
		if mustHaveAsked && !asked {
			return errors.New("request not found")
		}
		result := tx.Clauses(clause.OnConflict{DoNothing: true}).
			Create(&userrelationshipmodel.UserRelationship{FollowerID: followerID, FollowingID: followingID})
		if result.Error != nil {
			return result.Error
		}
		if result.RowsAffected == 0 {
			return errors.New("already following")
		}
		return addToFollowCounts(tx, followerID, followingID, 1)
	}); err != nil {
		return err
	}

	r.cache.Forget(context.Background(), userStatKey(followerID), userStatKey(followingID))
	r.invalidateFollowLists(followerID, followingID)
	ctx := context.Background()
	r.cache.Forget(ctx, followExistsKey(followerID, followingID))
	r.cache.Forget(ctx, userFollowingKey(followerID))
	r.cache.Forget(ctx, userFollowingSetKey(followerID))
	infrarepoShared.ForgetExploreOf(ctx, r.cache, followerID)
	_ = r.cache.InvalidateTags(ctx,
		infrarepoShared.FollowViewerTag(followerID),
		infrarepoShared.FollowViewerTag(followingID),
	)
	return nil
}

func (r *followRepository) Unfollow(followerID, followingID uint) error {
	if err := r.writeDB.Transaction(func(tx *gorm.DB) error {
		result := tx.Delete(&userrelationshipmodel.UserRelationship{}, "follower_id = ? AND following_id = ?", followerID, followingID)
		if result.Error != nil {
			return result.Error
		}
		asked, err := takeRequest(tx, followerID, followingID)
		if err != nil {
			return err
		}
		if result.RowsAffected == 0 {
			if asked {
				return nil
			}
			return errors.New("not following")
		}
		return addToFollowCounts(tx, followerID, followingID, -1)
	}); err != nil {
		return err
	}

	r.cache.Forget(context.Background(), userStatKey(followerID), userStatKey(followingID))
	r.invalidateFollowLists(followerID, followingID)
	ctx := context.Background()
	r.cache.Forget(ctx, followExistsKey(followerID, followingID))
	r.cache.Forget(ctx, userFollowingKey(followerID))
	r.cache.Forget(ctx, userFollowingSetKey(followerID))
	infrarepoShared.ForgetExploreOf(ctx, r.cache, followerID)
	_ = r.cache.InvalidateTags(ctx,
		infrarepoShared.FollowViewerTag(followerID),
		infrarepoShared.FollowViewerTag(followingID),
	)
	return nil
}

// addToFollowCounts writes both rows in the order of the ids, so two people who follow each other
// at the same moment never wait for one another.
func addToFollowCounts(tx *gorm.DB, followerID, followingID uint, delta int) error {
	add := func(userID uint, followers, following int) error {
		return tx.Exec(`
			INSERT INTO user_stats AS s (user_id, follower_count, following_count)
			VALUES (?, GREATEST(?, 0), GREATEST(?, 0))
			ON CONFLICT (user_id) DO UPDATE SET
				follower_count = GREATEST(s.follower_count + ?, 0),
				following_count = GREATEST(s.following_count + ?, 0)
		`, userID, followers, following, followers, following).Error
	}
	if followerID < followingID {
		if err := add(followerID, 0, delta); err != nil {
			return err
		}
		return add(followingID, delta, 0)
	}
	if err := add(followingID, delta, 0); err != nil {
		return err
	}
	return add(followerID, 0, delta)
}

func (r *followRepository) Exists(followerID, followingID uint) (bool, error) {
	ctx := context.Background()
	key := followExistsKey(followerID, followingID)
	var exists bool
	if err := r.cache.Get(ctx, key, &exists); err == nil {
		return exists, nil
	}
	if err := r.readDB.Model(&userrelationshipmodel.UserRelationship{}).
		Select("true").
		Where("follower_id = ? AND following_id = ?", followerID, followingID).
		Limit(1).
		Scan(&exists).Error; err != nil {
		return false, err
	}
	r.cache.Fill(ctx, key, exists, r.ttl)
	return exists, nil
}

func (r *followRepository) GetFollowingSet(ctx context.Context, followerID uint, targetIDs []uint) (map[uint]bool, error) {
	result := make(map[uint]bool, len(targetIDs))
	if len(targetIDs) == 0 {
		return result, nil
	}

	setKey := userFollowingSetKey(followerID)
	targetStrs := make([]string, len(targetIDs))
	for i, id := range targetIDs {
		targetStrs[i] = fmt.Sprintf("%d", id)
	}

	if r.cache != nil {
		if exists, err := r.cache.Exists(ctx, setKey); err == nil && exists {
			if flags, err := r.cache.SMIsMember(ctx, setKey, targetStrs); err == nil {
				for i, ok := range flags {
					if ok {
						result[targetIDs[i]] = true
					}
				}
				return result, nil
			}
		}
	}

	var followingIDs []uint
	if err := r.readDB.WithContext(ctx).
		Model(&userrelationshipmodel.UserRelationship{}).
		Where("follower_id = ?", followerID).
		Pluck("following_id", &followingIDs).Error; err != nil {
		return nil, err
	}

	if r.cache != nil && !r.cache.JustChanged(ctx, setKey) {
		members := make([]string, len(followingIDs))
		for i, id := range followingIDs {
			members[i] = fmt.Sprintf("%d", id)
		}
		_ = r.cache.SAddMany(ctx, setKey, members, followingSetTTL)
	}

	followingSet := make(map[uint]bool, len(followingIDs))
	for _, id := range followingIDs {
		followingSet[id] = true
	}
	for _, id := range targetIDs {
		if followingSet[id] {
			result[id] = true
		}
	}
	return result, nil
}

// isEmailQuery reports whether the mention query is a full email address
// (exactly one "@", non-empty local + domain, and a dot in the domain). Used to
// switch the mention search from username-LIKE to an exact email match.
func isEmailQuery(query string) bool {
	q := strings.TrimSpace(query)
	at := strings.IndexByte(q, '@')
	if at <= 0 || at != strings.LastIndexByte(q, '@') {
		return false
	}
	domain := q[at+1:]
	return domain != "" && strings.Contains(domain, ".") && !strings.HasSuffix(domain, ".")
}

func (r *followRepository) SearchMentionUsers(ctx context.Context, requesterID uint, query string) ([]exploremodel.ExploreUserResult, error) {
	pattern := infrarepoShared.LikePattern(query)
	var rows []explorerepo.ExploreUserRow
	db := r.readDB.WithContext(ctx).
		Table("users").
		Select(`
			users.user_id,
			users.name,
			users.user_name AS username,
			COALESCE(user_profiles.avatar_object_name, '') AS avatar_object_name,
			FALSE AS is_following
		`).
		Joins("JOIN roles ON roles.role_id = users.role_id").
		Joins("LEFT JOIN user_profiles ON user_profiles.user_id = users.user_id").
		Where("roles.name <> ?", "admin")
	// Tag-by-email: when the query is a full email address, match it exactly
	// against users.email instead of doing a username LIKE — so a pasted email
	// resolves to the email owner and never collides with a same-text username.
	if isEmailQuery(query) {
		db = db.Where("LOWER(users.email) = LOWER(?)", strings.TrimSpace(query))
	} else {
		db = db.Where("users.user_name ILIKE ? ESCAPE '\\'", pattern)
	}
	// Exclude users in a mutual block relationship with the requester.
	if requesterID != 0 {
		db = threadrepo.ApplyBlockFilterOnColumn(db, "users.user_id", requesterID)
	}
	if err := db.
		Order("users.created_at DESC").
		Limit(10).
		Scan(&rows).Error; err != nil {
		return nil, err
	}

	return mentionRowsToResults(rows), nil
}

// SearchMutualFollowIDs returns only the user IDs of mutual follows matching
// the query. The IDs are cached under FollowViewerTag(viewerID) — invalidated
// only when the follow graph changes (Follow / Unfollow). User-mutable fields
// (name, username, avatar) are NOT cached here; hydrate them with
// HydrateCompareUsers per request so profile edits show fresh.
func (r *followRepository) SearchMutualFollowIDs(ctx context.Context, viewerID uint, query string, limit int) ([]uint, error) {
	if limit < 1 || limit > 50 {
		limit = 10
	}

	key := mutualSearchKey(viewerID, query, limit)
	if r.cache != nil {
		var cached []uint
		if err := r.cache.Get(ctx, key, &cached); err == nil {
			return cached, nil
		}
	}

	var ids []uint
	db := r.readDB.WithContext(ctx).
		Table("users").
		Joins("JOIN user_relationships ur1 ON ur1.following_id = users.user_id AND ur1.follower_id = ?", viewerID).
		Joins("JOIN user_relationships ur2 ON ur2.follower_id = users.user_id AND ur2.following_id = ?", viewerID).
		Joins("JOIN roles ON roles.role_id = users.role_id").
		Where("roles.name <> ?", "admin").
		Where("users.user_id <> ?", viewerID)
	if query != "" {
		pattern := infrarepoShared.LikePattern(query)
		db = db.Where("users.user_name ILIKE ? ESCAPE '\\' OR users.name ILIKE ? ESCAPE '\\'", pattern, pattern)
	}
	if err := db.
		Order("users.user_name ASC").
		Limit(limit).
		Pluck("users.user_id", &ids).Error; err != nil {
		return nil, err
	}

	if r.cache != nil {
		_ = r.cache.Fill(ctx, key, ids, mutualSearchTTL)
		_ = r.cache.RegisterCacheKey(ctx, infrarepoShared.FollowViewerTag(viewerID), key)
	}
	return ids, nil
}

// HydrateCompareUsers loads fresh name/username/avatar for a small set
// of user IDs. Not cached — always reflects the latest profile edits.
// Ordered by user_name for stable display.
func (r *followRepository) HydrateCompareUsers(ctx context.Context, ids []uint) ([]exploremodel.ExploreUserResult, error) {
	if len(ids) == 0 {
		return nil, nil
	}
	var rows []explorerepo.ExploreUserRow
	if err := r.readDB.WithContext(ctx).
		Table("users").
		Select(`
			users.user_id,
			users.name,
			users.user_name AS username,
			COALESCE(user_profiles.avatar_object_name, '') AS avatar_object_name,
			TRUE AS is_following
		`).
		Joins("LEFT JOIN user_profiles ON user_profiles.user_id = users.user_id").
		Where("users.user_id IN ? AND users.delete_after IS NULL", ids).
		Order("users.user_name ASC").
		Scan(&rows).Error; err != nil {
		return nil, err
	}
	return mentionRowsToResults(rows), nil
}

func (r *followRepository) IsMutualFollow(ctx context.Context, viewerID, targetID uint) (bool, error) {
	if viewerID == targetID {
		return true, nil
	}

	key := mutualPairKey(viewerID, targetID)
	if r.cache != nil {
		var cached bool
		if err := r.cache.Get(ctx, key, &cached); err == nil {
			return cached, nil
		}
	}

	var count int64
	if err := r.readDB.WithContext(ctx).
		Model(&userrelationshipmodel.UserRelationship{}).
		Where(
			"(follower_id = ? AND following_id = ?) OR (follower_id = ? AND following_id = ?)",
			viewerID, targetID, targetID, viewerID,
		).
		Count(&count).Error; err != nil {
		return false, err
	}
	mutual := count == 2

	if r.cache != nil {
		_ = r.cache.Fill(ctx, key, mutual, mutualPairTTL)
		_ = r.cache.RegisterCacheKeyMany(ctx, []string{
			infrarepoShared.FollowViewerTag(viewerID),
			infrarepoShared.FollowViewerTag(targetID),
		}, key)
	}
	return mutual, nil
}

func mentionRowsToResults(rows []explorerepo.ExploreUserRow) []exploremodel.ExploreUserResult {
	users := make([]exploremodel.ExploreUserResult, len(rows))
	for i, row := range rows {
		users[i] = exploremodel.ExploreUserResult{
			UserID:           row.UserID,
			Name:             row.Name,
			Username:         row.Username,
			AvatarObjectName: row.AvatarObjectName,
			IsFollowing:      row.IsFollowing,
		}
	}
	return users
}

func (r *followRepository) GetStat(userID uint) (*userstatmodel.UserStat, error) {
	ctx := context.Background()
	key := userStatKey(userID)
	var stat userstatmodel.UserStat
	if err := r.cache.Get(ctx, key, &stat); err != nil {
		if err := r.writeDB.Clauses(clause.OnConflict{DoNothing: true}).FirstOrCreate(&stat, userstatmodel.UserStat{UserID: userID}).Error; err != nil {
			return nil, err
		}
		r.cache.Fill(ctx, key, stat, r.ttl)
	}
	return &stat, nil
}

func (r *followRepository) GetFollowing(userID uint, page, limit int) ([]usermodel.User, int64, error) {
	type cached struct {
		Users []usermodel.User
		Total int64
	}

	ctx := context.Background()
	var result cached
	key := followListKey(userID, "following", page, limit)
	if err := r.cache.Get(ctx, key, &result); err != nil {
		var total int64
		if err := r.readDB.Model(&userrelationshipmodel.UserRelationship{}).
			Where("follower_id = ?", userID).Where(infrarepoShared.NotLeaving("following_id")).
			Count(&total).Error; err != nil {
			return nil, 0, err
		}

		var users []usermodel.User
		offset := (page - 1) * limit
		if err := r.readDB.Model(&usermodel.User{}).
			Joins("JOIN user_relationships ON user_relationships.following_id = users.user_id").
			Where("user_relationships.follower_id = ? AND users.delete_after IS NULL", userID).
			Preload("Role").
			Order("user_relationships.created_at DESC").
			Offset(offset).Limit(limit).
			Find(&users).Error; err != nil {
			return nil, 0, err
		}
		result = cached{Users: users, Total: total}
		if err := r.cache.Fill(ctx, key, result, r.ttl); err == nil {
			r.cache.RegisterCacheKey(ctx, infrarepoShared.FollowListUserTag(userID, "following"), key)
			r.cache.RegisterCacheKey(ctx, infrarepoShared.FollowListGlobalTag(), key)
		}
	}
	return result.Users, result.Total, nil
}

func (r *followRepository) GetFollowers(userID uint, page, limit int) ([]usermodel.User, int64, error) {
	type cached struct {
		Users []usermodel.User
		Total int64
	}

	ctx := context.Background()
	var result cached
	key := followListKey(userID, "followers", page, limit)
	if err := r.cache.Get(ctx, key, &result); err != nil {
		var total int64
		if err := r.readDB.Model(&userrelationshipmodel.UserRelationship{}).
			Where("following_id = ?", userID).Where(infrarepoShared.NotLeaving("follower_id")).
			Count(&total).Error; err != nil {
			return nil, 0, err
		}

		var users []usermodel.User
		offset := (page - 1) * limit
		if err := r.readDB.Model(&usermodel.User{}).
			Joins("JOIN user_relationships ON user_relationships.follower_id = users.user_id").
			Where("user_relationships.following_id = ? AND users.delete_after IS NULL", userID).
			Preload("Role").
			Order("user_relationships.created_at DESC").
			Offset(offset).Limit(limit).
			Find(&users).Error; err != nil {
			return nil, 0, err
		}
		result = cached{Users: users, Total: total}
		if err := r.cache.Fill(ctx, key, result, r.ttl); err == nil {
			r.cache.RegisterCacheKey(ctx, infrarepoShared.FollowListUserTag(userID, "followers"), key)
			r.cache.RegisterCacheKey(ctx, infrarepoShared.FollowListGlobalTag(), key)
		}
	}
	return result.Users, result.Total, nil
}

func (r *followRepository) invalidateFollowLists(followerID, followingID uint) {
	ctx := context.Background()
	_ = r.cache.InvalidateTags(ctx,
		infrarepoShared.FollowListUserTag(followerID, "following"),
		infrarepoShared.FollowListUserTag(followingID, "followers"),
	)
}
