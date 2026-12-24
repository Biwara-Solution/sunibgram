package communitypinrepo

import (
	"context"

	"gorm.io/gorm"

	communitypinmodel "github.com/sunibgram/domain/model/community_pin"
	communitypinrepoiface "github.com/sunibgram/domain/repository/community_pin"
	"github.com/sunibgram/infrastructure/cache"
	infrarepoShared "github.com/sunibgram/infrastructure/repository/_shared"
)

type CommunityPinRepository struct {
	writeDB *gorm.DB
	readDB  *gorm.DB
	cache   *cache.Cache
}

func NewCommunityPinRepository(writeDB, readDB *gorm.DB, c *cache.Cache) communitypinrepoiface.ICommunityPinRepository {
	return &CommunityPinRepository{writeDB: writeDB, readDB: readDB, cache: c}
}

func (r *CommunityPinRepository) Pin(pin *communitypinmodel.UserCommunityPin) error {
	if err := r.writeDB.Create(pin).Error; err != nil {
		return err
	}
	infrarepoShared.ForgetExploreOf(context.Background(), r.cache, pin.UserID)
	return nil
}

func (r *CommunityPinRepository) Unpin(userID, communityID uint) error {
	if err := r.writeDB.
		Where("user_id = ? AND community_id = ?", userID, communityID).
		Delete(&communitypinmodel.UserCommunityPin{}).Error; err != nil {
		return err
	}
	infrarepoShared.ForgetExploreOf(context.Background(), r.cache, userID)
	return nil
}

func (r *CommunityPinRepository) Exists(userID, communityID uint) (bool, error) {
	var count int64
	err := r.readDB.Model(&communitypinmodel.UserCommunityPin{}).
		Where("user_id = ? AND community_id = ?", userID, communityID).
		Count(&count).Error
	return count > 0, err
}

func (r *CommunityPinRepository) CountByUser(userID uint) (int64, error) {
	var count int64
	err := r.readDB.Model(&communitypinmodel.UserCommunityPin{}).
		Where("user_id = ?", userID).
		Count(&count).Error
	return count, err
}
