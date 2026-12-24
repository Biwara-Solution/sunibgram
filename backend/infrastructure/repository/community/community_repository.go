package communityrepo

import (
	"context"
	"errors"
	"fmt"
	"strings"

	"gorm.io/gorm"

	communitymodel "github.com/sunibgram/domain/model/community"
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

// nameTaken gives words to the refusal when two people choose one name at the same moment.
func nameTaken(err error) error {
	if err != nil && strings.Contains(err.Error(), "SQLSTATE 23505") {
		return errors.New("community name already taken")
	}
	return err
}

func (r *communityRepository) SaveWithTx(tx *gorm.DB, community *communitymodel.Community) error {
	return nameTaken(tx.Create(community).Error)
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
	if err := r.readDB.Preload("Category").First(&community, id).Error; err != nil {
		return nil, err
	}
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

func (r *communityRepository) UpdateWithTx(tx *gorm.DB, community *communitymodel.Community) error {
	var categoryID any
	if community.CategoryID != nil {
		categoryID = *community.CategoryID
	}
	return nameTaken(tx.Model(&communitymodel.Community{}).Where("community_id = ?", community.CommunityID).UpdateColumns(map[string]any{
		"name":               community.Name,
		"description":        community.Description,
		"category_id":        categoryID,
		"visibility":         community.Visibility,
		"banner_object_name": community.BannerObjectName,
		"updated_at":         gorm.Expr("NOW()"),
	}).Error)
}

// Delete also removes the posts, events and members of the community: the tables are linked.
func (r *communityRepository) Delete(id uint) error {
	ctx := context.Background()
	posts := infrarepoShared.RecentPosts(ctx, r.readDB, "community_id = ?", id)
	if err := r.writeDB.Delete(&communitymodel.Community{}, id).Error; err != nil {
		return err
	}
	infrarepoShared.ForgetPosts(ctx, r.cache, posts...)
	r.Forget(id)
	return nil
}

func (r *communityRepository) Forget(id uint) {
	if r.cache == nil {
		return
	}
	ctx := context.Background()
	_ = r.cache.Delete(ctx, CommunityIDKey(id))
	infrarepoShared.ForgetRecentPosts(ctx, r.readDB, r.cache, "community_id = ?", id)
	infrarepoShared.InvalidateExploreCache(ctx, r.cache)
}
