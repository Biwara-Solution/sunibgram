package explorerepo

import (
	"context"
	"crypto/sha1"
	"encoding/hex"
	"fmt"
	"strings"
	"time"

	"gorm.io/gorm"

	communitymodel "github.com/sunibgram/domain/model/community"
	exploremodel "github.com/sunibgram/domain/model/explore"
	explorerepoiface "github.com/sunibgram/domain/repository/explore"
	"github.com/sunibgram/infrastructure/cache"
	infrarepoShared "github.com/sunibgram/infrastructure/repository/_shared"
	threadrepo "github.com/sunibgram/infrastructure/repository/thread"
)

const (
	exploreTTL       = 60 * time.Second
	exploreSearchTTL = 30 * time.Second
)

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
	FacultyName      string
	MutualCount      int
}

type exploreThreadRow struct {
	UserID  uint
	Content string
}

type cachedExploreCommunities struct {
	Communities []exploremodel.ExploreCommunityResult
	Total       int64
}

func NewExploreRepository(readDB *gorm.DB, c *cache.Cache) explorerepoiface.IExploreRepository {
	return &exploreRepository{readDB: readDB, cache: c, ttl: exploreTTL}
}

func (r *exploreRepository) ExploreSearch(ctx context.Context, query string, requesterID *uint, page, limit int) (*exploremodel.ExploreResult, error) {
	if limit < 1 || limit > 100 {
		limit = DefaultRepositoryExploreLimit
	}
	page = normalizeExplorePage(page)
	offset := (page - 1) * limit

	key := exploreSearchKey(query, requesterID, page, limit)
	var result exploremodel.ExploreResult
	if r.cache != nil {
		if err := r.cache.Get(ctx, key, &result); err == nil {
			return &result, nil
		}
	}

	users, err := r.exploreUsers(ctx, query, requesterID, offset, limit)
	if err != nil {
		return nil, err
	}
	threads, err := r.exploreThreads(ctx, query, requesterID, offset, limit)
	if err != nil {
		return nil, err
	}

	result = exploremodel.ExploreResult{Users: users, Threads: threads}
	if r.cache != nil {
		if err := r.cache.Set(ctx, key, result, exploreSearchTTL); err == nil {
			var viewer uint
			if requesterID != nil {
				viewer = *requesterID
			}
			r.registerKey(ctx, viewer, key)
		}
	}
	return &result, nil
}

func (r *exploreRepository) FindPeople(ctx context.Context, query string, requesterID uint, page, limit int) ([]exploremodel.ExploreUserResult, error) {
	if limit < 1 || limit > 100 {
		limit = DefaultRepositoryExploreLimit
	}
	page = normalizeExplorePage(page)
	offset := (page - 1) * limit

	key := fmt.Sprintf("explore:people:%s:viewer:%d:page:%d:limit:%d", exploreQueryHash(query), requesterID, page, limit)
	var users []exploremodel.ExploreUserResult
	if r.cache != nil {
		if err := r.cache.Get(ctx, key, &users); err == nil {
			return users, nil
		}
	}

	users, err := r.exploreUsers(ctx, query, &requesterID, offset, limit)
	if err != nil {
		return nil, err
	}
	if r.cache != nil {
		if err := r.cache.Set(ctx, key, users, r.ttl); err == nil {
			r.registerKey(ctx, requesterID, key)
		}
	}
	return users, nil
}

func (r *exploreRepository) FindCommunities(ctx context.Context, query string, requesterID uint, page, limit int) ([]exploremodel.ExploreCommunityResult, int64, error) {
	if limit < 1 || limit > 100 {
		limit = DefaultRepositoryExploreLimit
	}
	page = normalizeExplorePage(page)
	offset := (page - 1) * limit

	key := fmt.Sprintf("explore:communities:%s:viewer:%d:page:%d:limit:%d", exploreQueryHash(query), requesterID, page, limit)
	var result cachedExploreCommunities
	if r.cache != nil {
		if err := r.cache.Get(ctx, key, &result); err == nil {
			return result.Communities, result.Total, nil
		}
	}

	pattern := infrarepoShared.LikePattern(query)
	base := r.readDB.WithContext(ctx).
		Model(&communitymodel.Community{}).
		Joins("LEFT JOIN categories ON categories.id = communities.category_id").
		Where("communities.name ILIKE ? ESCAPE '\\' OR communities.description ILIKE ? ESCAPE '\\' OR categories.name ILIKE ? ESCAPE '\\'", pattern, pattern, pattern)

	var communities []exploremodel.ExploreCommunityResult
	if err := base.
		Select(`
			communities.community_id,
			communities.name,
			communities.member_count,
			COALESCE(communities.banner_object_name, '') AS banner_object_name,
			(community_members.user_id IS NOT NULL) AS is_join
		`).
		Joins("LEFT JOIN community_members ON community_members.community_id = communities.community_id AND community_members.user_id = ?", requesterID).
		Order("communities.member_count DESC, communities.created_at DESC").
		Offset(offset).
		Limit(limit + 1).
		Scan(&communities).Error; err != nil {
		return nil, 0, err
	}

	hasMore := len(communities) > limit
	if hasMore {
		communities = communities[:limit]
	}
	total := int64(offset + len(communities))
	if hasMore {
		total++
	}

	result = cachedExploreCommunities{Communities: communities, Total: total}
	if r.cache != nil {
		if err := r.cache.Set(ctx, key, result, r.ttl); err == nil {
			r.registerKey(ctx, requesterID, key)
		}
	}
	return communities, total, nil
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
		Table("user_relationships AS followed").
		Select(suggestionSelectColumns+", COUNT(DISTINCT followed.following_id) AS mutual_count").
		Joins("JOIN user_relationships AS suggested ON suggested.follower_id = followed.following_id").
		Joins("JOIN users ON users.user_id = suggested.following_id").
		Joins("JOIN roles ON roles.role_id = users.role_id").
		Joins("LEFT JOIN user_profiles ON user_profiles.user_id = users.user_id").
		Joins("LEFT JOIN user_relationships AS existing ON existing.follower_id = ? AND existing.following_id = suggested.following_id", requesterID).
		Where("followed.follower_id = ?", requesterID).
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
	` + facultyNameColumn

// facultyNameColumn gives one faculty per person, also when someone has two.
const facultyNameColumn = `COALESCE((SELECT f.faculty_name FROM user_faculties uf
	JOIN faculties f ON f.faculty_id = uf.faculty_id
	WHERE uf.user_id = users.user_id ORDER BY f.faculty_id LIMIT 1), '') AS faculty_name`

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
	if err := r.cache.Set(ctx, key, users, r.ttl); err == nil {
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

func (r *exploreRepository) exploreUsers(ctx context.Context, query string, requesterID *uint, offset, limit int) ([]exploremodel.ExploreUserResult, error) {
	pattern := infrarepoShared.LikePattern(query)
	viewerID := uint(0)
	if requesterID != nil {
		viewerID = *requesterID
	}

	var rows []ExploreUserRow
	db := r.readDB.WithContext(ctx).
		Table("users").
		Select(`
			users.user_id,
			users.name,
			users.user_name AS username,
			COALESCE(user_profiles.avatar_object_name, '') AS avatar_object_name,
			(user_relationships.following_id IS NOT NULL) AS is_following,
			`+facultyNameColumn).
		Joins("JOIN roles ON roles.role_id = users.role_id").
		Joins("LEFT JOIN user_profiles ON user_profiles.user_id = users.user_id").
		Joins("LEFT JOIN user_relationships ON user_relationships.following_id = users.user_id AND user_relationships.follower_id = ?", viewerID).
		Where("roles.name <> ?", "admin").
		// shortcut: ranks the newest 300 matches by name and by bio. Page past that when people need it.
		Where(`users.user_id IN (
			(SELECT user_id FROM users WHERE user_name ILIKE ? OR name ILIKE ? ORDER BY created_at DESC LIMIT 300)
			UNION
			(SELECT user_id FROM user_profiles WHERE bio ILIKE ? ORDER BY user_id DESC LIMIT 300))`, pattern, pattern, pattern)
	if viewerID != 0 {
		db = threadrepo.ApplyBlockFilterOnColumn(db, "users.user_id", viewerID)
	}
	if err := db.
		Order("users.created_at DESC").
		Offset(offset).
		Limit(limit).
		Scan(&rows).Error; err != nil {
		return nil, err
	}

	return mapExploreUserRows(rows), nil
}

func (r *exploreRepository) exploreThreads(ctx context.Context, query string, requesterID *uint, offset, limit int) ([]exploremodel.ExploreThreadResult, error) {
	pattern := infrarepoShared.LikePattern(query)
	var rows []exploreThreadRow
	// Only the newest matches are read: a common word is in more than 100,000 posts.
	newest := threadrepo.ApplyThreadVisibility(r.readDB.WithContext(ctx).Table("threads"), requesterID).
		Select("threads.user_id, threads.content, threads.created_at").
		Where("threads.type <> 'REPOST' AND threads.content ILIKE ?", pattern).
		Order("threads.created_at DESC, threads.thread_id DESC").Limit(200)
	different := r.readDB.WithContext(ctx).Table("(?) AS newest", newest).
		Select("DISTINCT ON (content) user_id, content, created_at").Order("content, created_at DESC")
	if err := r.readDB.WithContext(ctx).Table("(?) AS different", different).
		Order("created_at DESC").
		Offset(offset).
		Limit(limit).
		Scan(&rows).Error; err != nil {
		return nil, err
	}

	threads := make([]exploremodel.ExploreThreadResult, len(rows))
	for i, row := range rows {
		threads[i] = exploremodel.ExploreThreadResult{
			UserID:  row.UserID,
			Content: row.Content,
		}
	}
	return threads, nil
}

func exploreSearchKey(query string, requesterID *uint, page, limit int) string {
	viewer := "guest"
	if requesterID != nil {
		viewer = fmt.Sprintf("%d", *requesterID)
	}
	return fmt.Sprintf("explore:search:%s:%d:%d:viewer:%s", exploreQueryHash(query), page, limit, viewer)
}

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
