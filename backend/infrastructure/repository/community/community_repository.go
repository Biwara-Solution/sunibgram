package communityrepo

import (
	"context"
	"fmt"
	"time"

	"github.com/google/uuid"
	"gorm.io/gorm"

	categorymodel "github.com/sunibgram/domain/model/category"
	communitymodel "github.com/sunibgram/domain/model/community"
	communitydiscovermodel "github.com/sunibgram/domain/model/community_discover"
	communitymembermodel "github.com/sunibgram/domain/model/community_member"
	communityrepoiface "github.com/sunibgram/domain/repository/community"
	"github.com/sunibgram/infrastructure/cache"
	infrarepoShared "github.com/sunibgram/infrastructure/repository/_shared"
)

type communityRepository struct {
	writeDB *gorm.DB
	readDB  *gorm.DB
	cache   *cache.Cache
}

func NewCommunityRepository(writeDB, readDB *gorm.DB, c *cache.Cache) communityrepoiface.ICommunityRepository {
	return &communityRepository{writeDB: writeDB, readDB: readDB, cache: c}
}

func CommunityIDKey(id uint) string {
	return fmt.Sprintf("community:id:v2:%d", id)
}

func communityCreatedKey(userID uint, page, limit int) string {
	return fmt.Sprintf("community:created:%d:page:%d:limit:%d", userID, page, limit)
}

func communityJoinedKey(userID uint, page, limit int) string {
	return fmt.Sprintf("community:joined:%d:page:%d:limit:%d", userID, page, limit)
}

type cachedCommunities struct {
	Communities []communitymodel.Community
	Total       int64
}

func (r *communityRepository) Save(community *communitymodel.Community) error {
	return r.SaveWithTx(r.writeDB, community)
}

func (r *communityRepository) SaveWithTx(tx *gorm.DB, community *communitymodel.Community) error {
	if err := tx.Create(community).Error; err != nil {
		return err
	}
	r.invalidateCommunityCreate(community.UserID)
	return nil
}

func (r *communityRepository) Transaction(fn func(tx *gorm.DB) error) error {
	return r.writeDB.Transaction(fn)
}

func (r *communityRepository) FindByID(id uint) (*communitymodel.Community, error) {
	ctx := context.Background()
	key := CommunityIDKey(id)
	var community communitymodel.Community
	if r.cache != nil {
		if err := r.cache.Get(ctx, key, &community); err == nil {
			return &community, nil
		}
	}
	if err := r.readDB.Preload("User").Preload("Category").First(&community, id).Error; err != nil {
		return nil, err
	}
	topMembers, err := r.findTopMembers([]uint{id})
	if err != nil {
		return nil, err
	}
	community.TopMembers = topMembers[id]
	if r.cache != nil {
		if err := r.cache.Set(ctx, key, community, cache.DefaultTTL); err == nil {
			r.cache.RegisterCacheKey(ctx, infrarepoShared.CommunityIDGlobalTag(), key)
		}
	}
	return &community, nil
}

func (r *communityRepository) ExistsByName(name string, excludeID *uint) (bool, error) {
	var count int64
	query := r.readDB.Model(&communitymodel.Community{}).Where("LOWER(name) = LOWER(?)", name)
	if excludeID != nil {
		query = query.Where("community_id <> ?", *excludeID)
	}
	if err := query.Count(&count).Error; err != nil {
		return false, err
	}
	return count > 0, nil
}

// FindDiscover lists communities, largest first. An empty name or a nil category matches all.
func (r *communityRepository) FindDiscover(name string, categoryID *uuid.UUID, page, limit int) ([]communitydiscovermodel.DiscoverCommunity, error) {
	type communityRow struct {
		CommunityID       uint
		Name              string
		BannerObjectName  string
		CategoryID        *uuid.UUID
		CategoryName      string
		CategoryCreatedAt *time.Time
		MemberCount       int
	}

	var rows []communityRow
	q := r.readDB.Table("communities")
	if name != "" {
		q = q.Where("communities.name ILIKE ?", infrarepoShared.LikePattern(name))
	}
	if categoryID != nil {
		q = q.Where("communities.category_id = ?", *categoryID)
	}
	if err := q.
		Select(`
			communities.community_id,
			communities.name,
			COALESCE(communities.banner_object_name, '') AS banner_object_name,
			categories.id AS category_id,
			COALESCE(categories.name, '') AS category_name,
			categories.created_at AS category_created_at,
			communities.member_count
		`).
		Joins("LEFT JOIN categories ON categories.id = communities.category_id").
		Order("communities.member_count DESC, communities.community_id").
		Offset((page - 1) * limit).Limit(limit).
		Scan(&rows).Error; err != nil {
		return nil, err
	}

	communities := make([]communitydiscovermodel.DiscoverCommunity, len(rows))
	communityIDs := make([]uint, 0, len(rows))
	byID := make(map[uint]int, len(rows))
	for i, row := range rows {
		var category *categorymodel.Category
		if row.CategoryID != nil {
			category = &categorymodel.Category{
				ID:        *row.CategoryID,
				Name:      row.CategoryName,
				CreatedAt: *row.CategoryCreatedAt,
			}
		}
		communities[i] = communitydiscovermodel.DiscoverCommunity{
			CommunityID:      row.CommunityID,
			Name:             row.Name,
			BannerObjectName: row.BannerObjectName,
			Category:         category,
			MemberCount:      row.MemberCount,
			TopMembers:       []communitydiscovermodel.DiscoverCommunityMember{},
		}
		communityIDs = append(communityIDs, row.CommunityID)
		byID[row.CommunityID] = i
	}
	if len(communityIDs) == 0 {
		return communities, nil
	}

	topMembers, err := r.findTopMembers(communityIDs)
	if err != nil {
		return nil, err
	}

	for communityID, members := range topMembers {
		if idx, ok := byID[communityID]; ok {
			communities[idx].TopMembers = members
		}
	}

	return communities, nil
}

// findTopMembers returns five faces per community: the most followed of its first 200 members.
func (r *communityRepository) findTopMembers(communityIDs []uint) (map[uint][]communitydiscovermodel.DiscoverCommunityMember, error) {
	topMembers := make(map[uint][]communitydiscovermodel.DiscoverCommunityMember, len(communityIDs))
	if len(communityIDs) == 0 {
		return topMembers, nil
	}

	type memberRow struct {
		CommunityID      uint
		UserID           uint
		AvatarObjectName string
	}

	var memberRows []memberRow
	if err := r.readDB.
		Raw(`
			SELECT top.community_id, top.user_id, COALESCE(user_profiles.avatar_object_name, '') AS avatar_object_name
			FROM communities
			CROSS JOIN LATERAL (
				SELECT early.community_id, early.user_id, COALESCE(user_stats.follower_count, 0) AS followers
				FROM (
					SELECT community_id, user_id FROM community_members
					WHERE community_members.community_id = communities.community_id
					ORDER BY joined_at LIMIT 200
				) early
				LEFT JOIN user_stats ON user_stats.user_id = early.user_id
				ORDER BY followers DESC, early.user_id LIMIT 5
			) top
			LEFT JOIN user_profiles ON user_profiles.user_id = top.user_id
			WHERE communities.community_id IN ?
			ORDER BY top.community_id, top.followers DESC, top.user_id
		`, communityIDs).
		Scan(&memberRows).Error; err != nil {
		return nil, err
	}

	for _, row := range memberRows {
		topMembers[row.CommunityID] = append(topMembers[row.CommunityID], communitydiscovermodel.DiscoverCommunityMember{
			UserID:           row.UserID,
			AvatarObjectName: row.AvatarObjectName,
		})
	}

	return topMembers, nil
}

func (r *communityRepository) Update(community *communitymodel.Community) error {
	return r.UpdateWithTx(r.writeDB, community)
}

func (r *communityRepository) UpdateWithTx(tx *gorm.DB, community *communitymodel.Community) error {
	var categoryID any
	if community.CategoryID != nil {
		categoryID = *community.CategoryID
	}
	if err := tx.Model(&communitymodel.Community{}).Where("community_id = ?", community.CommunityID).UpdateColumns(map[string]any{
		"name":               community.Name,
		"description":        community.Description,
		"category_id":        categoryID,
		"visibility":         community.Visibility,
		"banner_object_name": community.BannerObjectName,
		"updated_at":         gorm.Expr("NOW()"),
	}).Error; err != nil {
		return err
	}
	r.invalidateCommunityUpdate(community.CommunityID, community.UserID)
	return nil
}

func (r *communityRepository) Delete(id uint) error {
	var community communitymodel.Community
	_ = r.writeDB.Select("community_id", "user_id").First(&community, id).Error
	if err := r.writeDB.Transaction(func(tx *gorm.DB) error {
		if err := tx.Where("community_id = ?", id).Delete(&communitymembermodel.CommunityMember{}).Error; err != nil {
			return err
		}
		return tx.Delete(&communitymodel.Community{}, id).Error
	}); err != nil {
		return err
	}
	r.invalidateCommunityDelete(id, community.UserID)
	return nil
}

func (r *communityRepository) FindByCreatorID(userID uint, page, limit int) ([]communitymodel.Community, int64, error) {
	ctx := context.Background()
	key := communityCreatedKey(userID, page, limit)
	var result cachedCommunities
	if r.cache != nil {
		if err := r.cache.Get(ctx, key, &result); err == nil {
			return result.Communities, result.Total, nil
		}
	}

	var communities []communitymodel.Community
	var total int64
	r.readDB.Model(&communitymodel.Community{}).Where("user_id = ?", userID).Count(&total)
	offset := (page - 1) * limit
	if err := r.readDB.Preload("User").Preload("Category").Where("user_id = ?", userID).Order("created_at DESC").Offset(offset).Limit(limit).Find(&communities).Error; err != nil {
		return nil, 0, err
	}
	if r.cache != nil {
		result = cachedCommunities{Communities: communities, Total: total}
		if err := r.cache.Set(ctx, key, result, cache.DefaultTTL); err == nil {
			r.cache.RegisterCacheKey(ctx, infrarepoShared.CommunityListsByUserTag(userID), key)
			r.cache.RegisterCacheKey(ctx, infrarepoShared.CommunityListsGlobalTag(), key)
		}
	}
	return communities, total, nil
}

func (r *communityRepository) FindJoinedByUserID(userID uint, page, limit int) ([]communitymodel.Community, int64, error) {
	ctx := context.Background()
	key := communityJoinedKey(userID, page, limit)
	var result cachedCommunities
	if r.cache != nil {
		if err := r.cache.Get(ctx, key, &result); err == nil {
			return result.Communities, result.Total, nil
		}
	}

	var communities []communitymodel.Community
	var total int64
	r.readDB.Model(&communitymodel.Community{}).
		Joins("JOIN community_members ON community_members.community_id = communities.community_id").
		Where("community_members.user_id = ?", userID).
		Count(&total)
	offset := (page - 1) * limit
	if err := r.readDB.Preload("User").Preload("Category").
		Joins("JOIN community_members ON community_members.community_id = communities.community_id").
		Where("community_members.user_id = ?", userID).
		Order("community_members.joined_at DESC").
		Offset(offset).Limit(limit).
		Find(&communities).Error; err != nil {
		return nil, 0, err
	}
	if r.cache != nil {
		result = cachedCommunities{Communities: communities, Total: total}
		if err := r.cache.Set(ctx, key, result, cache.DefaultTTL); err == nil {
			r.cache.RegisterCacheKey(ctx, infrarepoShared.CommunityListsByUserTag(userID), key)
			r.cache.RegisterCacheKey(ctx, infrarepoShared.CommunityListsGlobalTag(), key)
		}
	}
	return communities, total, nil
}

func (r *communityRepository) invalidateCommunityCreate(creatorID uint) {
	if r.cache == nil {
		return
	}
	ctx := context.Background()
	_ = r.cache.InvalidateTag(ctx, infrarepoShared.CommunityListsByUserTag(creatorID))
	infrarepoShared.InvalidateExploreCache(ctx, r.cache)
}

func (r *communityRepository) invalidateCommunityUpdate(id, creatorID uint) {
	if r.cache == nil {
		return
	}
	ctx := context.Background()
	_ = r.cache.Delete(ctx, CommunityIDKey(id), fmt.Sprintf("community:about:admins:%d", id))
	_ = r.cache.InvalidateTags(ctx,
		infrarepoShared.CommunityListsByUserTag(creatorID),
		infrarepoShared.CommunityMembersTag(id),
	)
	r.invalidateCommunityThreadCaches(ctx, id)
	infrarepoShared.InvalidateExploreCache(ctx, r.cache)
}

func (r *communityRepository) invalidateCommunityDelete(id, creatorID uint) {
	r.invalidateCommunityUpdate(id, creatorID)
	if r.cache == nil {
		return
	}
	ctx := context.Background()
	_ = r.cache.InvalidateTag(ctx, infrarepoShared.CommunityListsGlobalTag())
	infrarepoShared.InvalidateExploreCache(ctx, r.cache)
}

func (r *communityRepository) invalidateCommunityThreadCaches(ctx context.Context, communityID uint) {
	infrarepoShared.ForgetRecentPosts(ctx, r.readDB, r.cache, "community_id = ?", communityID)
}
