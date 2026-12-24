package explorerepo

import (
	"context"
	"crypto/sha1"
	"encoding/hex"
	"fmt"
	"strings"
	"time"

	"gorm.io/gorm"

	exploremodel "github.com/sunibgram/domain/model/explore"
	explorerepoiface "github.com/sunibgram/domain/repository/explore"
	"github.com/sunibgram/infrastructure/cache"
	infrarepoShared "github.com/sunibgram/infrastructure/repository/_shared"
	threadrepo "github.com/sunibgram/infrastructure/repository/thread"
)

const exploreTTL = time.Minute

// Longer than the app keeps them (5 minutes), so its next question finds them. A follow, block, join or
// mute drops them at once.
const suggestionsTTL = 10 * time.Minute

func normalizeExplorePage(page int) int {
	if page < 1 {
		return 1
	}
	if page > 10000 {
		return 10000
	}
	return page
}

type exploreRepository struct {
	readDB *gorm.DB
	cache  *cache.Cache
	ttl    time.Duration
}

type ExploreUserRow struct {
	UserID           uint
	Name             string
	Username         string
	Bio              string
	AvatarObjectName string
	IsFollowing      bool
	FollowsYou       bool
	FacultyName      string
	MutualCount      int
}

func NewExploreRepository(readDB *gorm.DB, c *cache.Cache) explorerepoiface.IExploreRepository {
	return &exploreRepository{readDB: readDB, cache: c, ttl: exploreTTL}
}

// peopleSQL first gathers matches: people the reader follows, names that start with the words, names
// and bios that contain them. Then it ranks them: the exact name, followed people, names that start
// with the words, and the rest by followers.
// shortcut: each source gives 300 matches. Raise it when people page past that for a common word.
const peopleSQL = `WITH found AS (
	(SELECT u.user_id FROM user_relationships r JOIN users u ON u.user_id = r.following_id
		WHERE r.follower_id = @v AND (u.user_name ILIKE @any OR u.name ILIKE @any) LIMIT 300)
	UNION (SELECT user_id FROM users WHERE user_name ILIKE @start OR name ILIKE @start ORDER BY length(user_name), user_id LIMIT 300)
	UNION (SELECT user_id FROM users WHERE user_name ILIKE @any OR name ILIKE @any ORDER BY created_at DESC LIMIT 300)
	UNION (SELECT user_id FROM user_profiles WHERE bio ILIKE @any ORDER BY user_id DESC LIMIT 300)
), page AS (
	SELECT users.user_id, users.name, users.user_name AS username,
		(user_name ILIKE @exact) AS is_exact, (user_name ILIKE @start OR name ILIKE @start) AS is_start,
		EXISTS (SELECT 1 FROM user_relationships r WHERE r.follower_id = @v AND r.following_id = users.user_id) AS is_following,
		COALESCE((SELECT follower_count FROM user_stats WHERE user_stats.user_id = users.user_id), 0) AS followers
	FROM users
	WHERE users.user_id IN (SELECT user_id FROM found)
		AND users.role_id NOT IN (SELECT role_id FROM roles WHERE name = 'admin')
		AND NOT EXISTS (SELECT 1 FROM user_blocks b
			WHERE (b.blocker_id = @v AND b.blocked_id = users.user_id) OR (b.blocker_id = users.user_id AND b.blocked_id = @v))
		AND users.delete_after IS NULL
	ORDER BY is_exact DESC, is_following DESC, is_start DESC, followers DESC, user_id
	LIMIT @limit OFFSET @offset
)
SELECT users.*, COALESCE(p.bio, '') AS bio, COALESCE(p.avatar_object_name, '') AS avatar_object_name, ` + infrarepoShared.FacultyNameColumn + `,
	EXISTS (SELECT 1 FROM user_relationships r WHERE r.follower_id = users.user_id AND r.following_id = @v) AS follows_you,
	(SELECT count(*) FROM user_relationships mine
		JOIN user_relationships theirs ON theirs.follower_id = mine.following_id AND theirs.following_id = users.user_id
		WHERE mine.follower_id = @v) AS mutual_count
FROM page AS users LEFT JOIN user_profiles p ON p.user_id = users.user_id
ORDER BY is_exact DESC, is_following DESC, is_start DESC, followers DESC, users.user_id`

func (r *exploreRepository) FindPeople(ctx context.Context, query string, requesterID uint, page, limit int) ([]exploremodel.ExploreUserResult, error) {
	limit, offset := clampExploreLimitOffset(limit, page)
	key := fmt.Sprintf("explore:people:%s:viewer:%d:page:%d:limit:%d", exploreQueryHash(query), requesterID, page, limit)
	if users, ok := r.getCachedSuggestions(ctx, key); ok {
		return users, nil
	}
	query = infrarepoShared.EscapeLike(query)
	var rows []ExploreUserRow
	if err := r.readDB.WithContext(ctx).Raw(peopleSQL, map[string]any{
		"v": requesterID, "exact": query, "start": query + "%", "any": "%" + query + "%", "limit": limit, "offset": offset,
	}).Scan(&rows).Error; err != nil {
		return nil, err
	}
	users := mapExploreUserRows(rows)
	r.cacheSuggestions(ctx, requesterID, key, users)
	return users, nil
}

// FindCommunities lists communities, private ones too: students can ask to join them. A search puts
// names that start with the words first. Your own communities start with the pinned ones, then the
// ones you joined last. The rest is sorted by size. Communities that banned you are left out.
func (r *exploreRepository) FindCommunities(ctx context.Context, filter exploremodel.CommunityFilter, requesterID uint, page, limit int) ([]exploremodel.ExploreCommunityResult, error) {
	limit, offset := clampExploreLimitOffset(limit, page)
	category := ""
	if filter.CategoryID != nil {
		category = filter.CategoryID.String()
	}
	key := fmt.Sprintf("explore:communities:%s:%s:%s:viewer:%d:page:%d:limit:%d", exploreQueryHash(filter.Query), category, filter.Membership, requesterID, page, limit)
	var communities []exploremodel.ExploreCommunityResult
	if err := r.cache.Get(ctx, key, &communities); err == nil {
		return communities, nil
	}
	where, order := "NOT EXISTS (SELECT 1 FROM community_bans ban WHERE ban.community_id = c.community_id AND ban.user_id = @v)", ""
	if filter.Query != "" {
		where += " AND (c.name ILIKE @any OR c.description ILIKE @any OR cat.name ILIKE @any)"
		order = "c.name ILIKE @start DESC, "
	}
	if filter.CategoryID != nil {
		where += " AND c.category_id = @category"
	}
	switch filter.Membership {
	case exploremodel.CommunitiesJoined:
		where += " AND m.user_id IS NOT NULL"
		order += "is_pinned DESC, m.joined_at DESC, "
	case exploremodel.CommunitiesNotJoined:
		where += " AND m.user_id IS NULL"
	}
	query := infrarepoShared.EscapeLike(filter.Query)
	if err := r.readDB.WithContext(ctx).Raw(`SELECT c.community_id, c.name, COALESCE(c.description, '') AS description,
			COALESCE(cat.name, '') AS category_name, c.visibility = 'PRIVATE' AS is_private, c.member_count,
			COALESCE(c.banner_object_name, '') AS banner_object_name,
			m.user_id IS NOT NULL AS is_join,
			EXISTS (SELECT 1 FROM user_community_pins p WHERE p.community_id = c.community_id AND p.user_id = @v) AS is_pinned,
			EXISTS (SELECT 1 FROM community_requests q WHERE q.community_id = c.community_id AND q.user_id = @v AND q.status = 'PENDING') AS is_requested
		FROM communities c LEFT JOIN categories cat ON cat.id = c.category_id
		LEFT JOIN community_members m ON m.community_id = c.community_id AND m.user_id = @v
		WHERE `+where+` ORDER BY `+order+`c.member_count DESC, c.community_id
		LIMIT @limit OFFSET @offset`,
		map[string]any{"v": requesterID, "start": query + "%", "any": "%" + query + "%", "category": category, "limit": limit, "offset": offset},
	).Scan(&communities).Error; err != nil {
		return nil, err
	}
	if err := r.cache.Fill(ctx, key, communities, r.ttl); err == nil {
		r.registerKey(ctx, requesterID, key)
	}
	return communities, nil
}

// FindFacultySuggestions suggests people who share at least one faculty with the
// requester and whom the requester does not already follow. Empty if the
// requester has no faculty (or no faculty peers left to suggest).
func (r *exploreRepository) FindFacultySuggestions(ctx context.Context, requesterID uint, page, limit int) ([]exploremodel.ExploreUserResult, error) {
	limit, offset := clampExploreLimitOffset(limit, page)

	key := exploreSectionKey("suggested_faculty", "", fmt.Sprintf("%d:page:%d", requesterID, page), limit)
	if users, ok := r.getCachedSuggestions(ctx, key); ok {
		return users, nil
	}

	var rows []ExploreUserRow
	db := r.readDB.WithContext(ctx).
		Table("user_faculties AS me").
		Select(suggestionSelectColumns).
		Joins("JOIN user_faculties AS peer ON peer.faculty_id = me.faculty_id AND peer.user_id <> me.user_id").
		Joins("JOIN users ON users.user_id = peer.user_id").
		Joins("JOIN roles ON roles.role_id = users.role_id").
		Joins("LEFT JOIN user_profiles ON user_profiles.user_id = users.user_id").
		Joins("LEFT JOIN user_relationships AS existing ON existing.follower_id = ? AND existing.following_id = peer.user_id", requesterID).
		Where("me.user_id = ?", requesterID).
		Where("existing.following_id IS NULL").
		Where("roles.name <> ?", "admin")
	db = threadrepo.ApplyBlockFilterOnColumn(db, "users.user_id", requesterID)
	if err := db.
		Group(suggestionGroupColumns).
		Order("users.created_at DESC").
		Offset(offset).
		Limit(limit).
		Scan(&rows).Error; err != nil {
		return nil, err
	}

	users := mapExploreUserRows(rows)
	r.cacheSuggestions(ctx, requesterID, key, users)
	return users, nil
}

// The newest accounts someone follows say enough about who else they may know.
const suggestFrom = 500

// FindMutualSuggestions ranks mutual-following candidates (friends-of-friends):
// people followed by the accounts the requester already follows, ordered by
// shared-connection count. Empty if the requester follows nobody.
func (r *exploreRepository) FindMutualSuggestions(ctx context.Context, requesterID uint, page, limit int) ([]exploremodel.ExploreUserResult, error) {
	limit, offset := clampExploreLimitOffset(limit, page)

	key := exploreSectionKey("suggested_mutual", "", fmt.Sprintf("%d:page:%d", requesterID, page), limit)
	if users, ok := r.getCachedSuggestions(ctx, key); ok {
		return users, nil
	}

	var rows []ExploreUserRow
	db := r.readDB.WithContext(ctx).
		Table("(SELECT * FROM user_relationships WHERE follower_id = ? ORDER BY created_at DESC LIMIT ?) AS followed", requesterID, suggestFrom).
		Select(suggestionSelectColumns+", COUNT(DISTINCT followed.following_id) AS mutual_count").
		Joins("JOIN user_relationships AS suggested ON suggested.follower_id = followed.following_id").
		Joins("JOIN users ON users.user_id = suggested.following_id").
		Joins("JOIN roles ON roles.role_id = users.role_id").
		Joins("LEFT JOIN user_profiles ON user_profiles.user_id = users.user_id").
		Joins("LEFT JOIN user_relationships AS existing ON existing.follower_id = ? AND existing.following_id = suggested.following_id", requesterID).
		Where("suggested.following_id <> ?", requesterID).
		Where("existing.following_id IS NULL").
		Where("roles.name <> ?", "admin")
	db = threadrepo.ApplyBlockFilterOnColumn(db, "users.user_id", requesterID)
	if err := db.
		Group(suggestionGroupColumns).
		Order("mutual_count DESC, users.created_at DESC").
		Offset(offset).
		Limit(limit).
		Scan(&rows).Error; err != nil {
		return nil, err
	}

	users := mapExploreUserRows(rows)
	r.cacheSuggestions(ctx, requesterID, key, users)
	return users, nil
}

// FindRandomSuggestions returns random people on the app whom the requester does
// not already follow. Used as the last-resort fallback for the preview widget.
// shortcut: it sorts everyone, 75 ms with 100,000 people. Pick a random starting id when the app grows past that.
func (r *exploreRepository) FindRandomSuggestions(ctx context.Context, requesterID uint, page, limit int) ([]exploremodel.ExploreUserResult, error) {
	limit, offset := clampExploreLimitOffset(limit, page)

	key := exploreSectionKey("suggested_random", "", fmt.Sprintf("%d:page:%d", requesterID, page), limit)
	if users, ok := r.getCachedSuggestions(ctx, key); ok {
		return users, nil
	}

	var rows []ExploreUserRow
	db := r.readDB.WithContext(ctx).
		Table("users").
		Select(suggestionSelectColumns).
		Joins("JOIN roles ON roles.role_id = users.role_id").
		Joins("LEFT JOIN user_profiles ON user_profiles.user_id = users.user_id").
		Joins("LEFT JOIN user_relationships AS existing ON existing.follower_id = ? AND existing.following_id = users.user_id", requesterID).
		Where("users.user_id <> ?", requesterID).
		Where("existing.following_id IS NULL").
		Where("roles.name <> ?", "admin")
	db = threadrepo.ApplyBlockFilterOnColumn(db, "users.user_id", requesterID)
	if err := db.
		Order("RANDOM()").
		Offset(offset).
		Limit(limit).
		Scan(&rows).Error; err != nil {
		return nil, err
	}

	users := mapExploreUserRows(rows)
	r.cacheSuggestions(ctx, requesterID, key, users)
	return users, nil
}

// suggestionSelectColumns / suggestionGroupColumns are shared by both suggestion
// queries so the projected fields (incl. bio) and GROUP BY stay in lockstep.
const suggestionSelectColumns = `
	users.user_id,
	users.name,
	users.user_name AS username,
	COALESCE(user_profiles.bio, '') AS bio,
	COALESCE(user_profiles.avatar_object_name, '') AS avatar_object_name,
	FALSE AS is_following,
	` + infrarepoShared.FacultyNameColumn

const suggestionGroupColumns = "users.user_id, users.name, users.user_name, users.created_at, user_profiles.bio, user_profiles.avatar_object_name"

func mapExploreUserRows(rows []ExploreUserRow) []exploremodel.ExploreUserResult {
	users := make([]exploremodel.ExploreUserResult, len(rows))
	for i, row := range rows {
		users[i] = exploremodel.ExploreUserResult{
			UserID:           row.UserID,
			Name:             row.Name,
			Username:         row.Username,
			Bio:              row.Bio,
			AvatarObjectName: row.AvatarObjectName,
			IsFollowing:      row.IsFollowing,
			FollowsYou:       row.FollowsYou,
			FacultyName:      row.FacultyName,
			MutualCount:      row.MutualCount,
		}
	}
	return users
}

func (r *exploreRepository) getCachedSuggestions(ctx context.Context, key string) ([]exploremodel.ExploreUserResult, bool) {
	if r.cache == nil {
		return nil, false
	}
	var users []exploremodel.ExploreUserResult
	if err := r.cache.Get(ctx, key, &users); err == nil {
		return users, true
	}
	return nil, false
}

func (r *exploreRepository) cacheSuggestions(ctx context.Context, requesterID uint, key string, users []exploremodel.ExploreUserResult) {
	if r.cache == nil {
		return
	}
	if err := r.cache.Fill(ctx, key, users, suggestionsTTL); err == nil {
		r.registerKey(ctx, requesterID, key)
	}
}

func (r *exploreRepository) registerKey(ctx context.Context, viewerID uint, key string) {
	r.cache.RegisterCacheKeyMany(ctx, []string{infrarepoShared.ExploreGlobalTag(), infrarepoShared.ExploreViewerTag(viewerID)}, key)
}

// clampExploreLimitOffset normalizes the limit/page pair and returns the
// effective limit and DB offset.
func clampExploreLimitOffset(limit, page int) (int, int) {
	if limit < 1 || limit > 100 {
		limit = DefaultRepositoryExploreLimit
	}
	page = normalizeExplorePage(page)
	return limit, (page - 1) * limit
}

const DefaultRepositoryExploreLimit = 20

func exploreSectionKey(section, query, viewer string, limit int) string {
	sum := exploreQueryHash(query)
	if section == "" {
		return fmt.Sprintf("explore:%s:viewer:%s:limit:%d", sum, viewer, limit)
	}
	return fmt.Sprintf("explore:%s:%s:viewer:%s:limit:%d", section, sum, viewer, limit)
}

func exploreQueryHash(query string) string {
	sum := sha1.Sum([]byte(strings.ToLower(strings.TrimSpace(query))))
	return hex.EncodeToString(sum[:])
}
