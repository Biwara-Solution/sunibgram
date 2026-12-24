package communityrepo

import (
	"context"
	"errors"
	"fmt"
	"strings"
	"time"

	"gorm.io/gorm"

	communitymodel "github.com/sunibgram/domain/model/community"
	communitymembermodel "github.com/sunibgram/domain/model/community_member"
	communityrulemodel "github.com/sunibgram/domain/model/community_rule"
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

func (r *communityRepository) Create(community *communitymodel.Community, rules []string) error {
	if err := r.writeDB.Transaction(func(tx *gorm.DB) error {
		if err := nameTaken(tx.Create(community).Error); err != nil {
			return err
		}
		now := time.Now()
		if err := tx.Create(&communitymembermodel.CommunityMember{
			CommunityID: community.CommunityID, UserID: community.UserID, Role: communitymembermodel.CommunityMemberRoleAdmin, JoinedAt: now, AdminSince: &now,
		}).Error; err != nil {
			return err
		}
		return addRules(tx, community.CommunityID, 1, rules)
	}); err != nil {
		return err
	}
	if r.cache != nil {
		infrarepoShared.ForgetExploreOf(context.Background(), r.cache, community.UserID)
	}
	return nil
}

func addRules(tx *gorm.DB, communityID uint, first int, texts []string) error {
	if len(texts) == 0 {
		return nil
	}
	rules := make([]communityrulemodel.CommunityRule, len(texts))
	for i, text := range texts {
		rules[i] = communityrulemodel.CommunityRule{CommunityID: communityID, OrderNum: first + i, Text: text}
	}
	return tx.Create(&rules).Error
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
		if err := r.cache.Fill(ctx, key, community, cache.DefaultTTL); err == nil {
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

func (r *communityRepository) Update(community *communitymodel.Community, keepRules []uint, newRules []string) error {
	id := community.CommunityID
	if err := r.writeDB.Transaction(func(tx *gorm.DB) error {
		if err := nameTaken(tx.Model(&communitymodel.Community{}).Where("community_id = ?", id).UpdateColumns(map[string]any{
			"name":               community.Name,
			"description":        community.Description,
			"category_id":        community.CategoryID,
			"visibility":         community.Visibility,
			"banner_object_name": community.BannerObjectName,
			"updated_at":         gorm.Expr("NOW()"),
		}).Error); err != nil {
			return err
		}
		if err := tx.Where("community_id = ? AND id NOT IN ?", id, append([]uint{0}, keepRules...)).
			Delete(&communityrulemodel.CommunityRule{}).Error; err != nil {
			return err
		}
		// First to numbers that nobody has, because two rules may not have the same number.
		for _, sign := range []int{-1, 1} {
			for i, rule := range keepRules {
				if err := tx.Model(&communityrulemodel.CommunityRule{}).Where("id = ?", rule).Update("order_num", sign*(i+1)).Error; err != nil {
					return err
				}
			}
		}
		return addRules(tx, id, len(keepRules)+1, newRules)
	}); err != nil {
		return err
	}
	r.forget(id)
	return nil
}

// Delete also removes the posts, events and members of the community: the tables are linked.
func (r *communityRepository) Delete(id uint) error {
	ctx := context.Background()
	posts := infrarepoShared.RecentPosts(ctx, r.readDB, "community_id = ?", id)
	if err := r.writeDB.Delete(&communitymodel.Community{}, id).Error; err != nil {
		return err
	}
	infrarepoShared.ForgetPosts(ctx, r.cache, posts...)
	r.forget(id)
	return nil
}

// forget drops everything that shows the name, category or privacy of the community.
func (r *communityRepository) forget(id uint) {
	if r.cache == nil {
		return
	}
	ctx := context.Background()
	_ = r.cache.Forget(ctx, CommunityIDKey(id))
	infrarepoShared.ForgetRecentPosts(ctx, r.readDB, r.cache, "community_id = ?", id)
	infrarepoShared.InvalidateExploreCache(ctx, r.cache)
}
