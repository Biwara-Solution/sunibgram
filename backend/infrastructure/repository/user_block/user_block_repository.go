package userblockrepo

import (
	"context"
	"errors"
	"fmt"
	"time"

	"gorm.io/gorm"
	"gorm.io/gorm/clause"

	userblockmodel "github.com/sunibgram/domain/model/user_block"
	userblockrepoiface "github.com/sunibgram/domain/repository/user_block"
	"github.com/sunibgram/infrastructure/cache"
	infrarepoShared "github.com/sunibgram/infrastructure/repository/_shared"
)

type userBlockRepository struct {
	writeDB *gorm.DB
	readDB  *gorm.DB
	cache   *cache.Cache
	ttl     time.Duration
}

func NewUserBlockRepository(writeDB, readDB *gorm.DB, c *cache.Cache) userblockrepoiface.IUserBlockRepository {
	return &userBlockRepository{
		writeDB: writeDB,
		readDB:  readDB,
		cache:   c,
		ttl:     cache.DefaultTTL,
	}
}

func blockExistsKey(viewerID, targetID uint) string {
	lo, hi := viewerID, targetID
	if lo > hi {
		lo, hi = hi, lo
	}
	return fmt.Sprintf("block:exists:%d:%d", lo, hi)
}

func (r *userBlockRepository) Block(blockerID, blockedID uint) error {
	if blockerID == blockedID {
		return errors.New("cannot block yourself")
	}

	block := userblockmodel.UserBlock{BlockerID: blockerID, BlockedID: blockedID}
	made := r.writeDB.Clauses(clause.OnConflict{DoNothing: true}).Create(&block)
	if made.Error != nil {
		return made.Error
	}
	if made.RowsAffected == 0 {
		return errors.New("already blocked")
	}

	r.invalidate(blockerID, blockedID)
	return nil
}

func (r *userBlockRepository) Unblock(blockerID, blockedID uint) error {
	result := r.writeDB.Delete(&userblockmodel.UserBlock{}, "blocker_id = ? AND blocked_id = ?", blockerID, blockedID)
	if result.Error != nil {
		return result.Error
	}
	if result.RowsAffected == 0 {
		return errors.New("not blocked")
	}

	r.invalidate(blockerID, blockedID)
	return nil
}

func (r *userBlockRepository) invalidate(blockerID, blockedID uint) {
	ctx := context.Background()
	r.cache.Forget(ctx, blockExistsKey(blockerID, blockedID))
	infrarepoShared.ForgetExploreOf(ctx, r.cache, blockerID, blockedID)
}

func (r *userBlockRepository) IsBlocked(viewerID, targetID uint) (bool, error) {
	ctx := context.Background()
	key := blockExistsKey(viewerID, targetID)
	var exists bool
	if err := r.cache.Get(ctx, key, &exists); err == nil {
		return exists, nil
	}
	if err := r.readDB.Model(&userblockmodel.UserBlock{}).
		Select("1").
		Where("(blocker_id = ? AND blocked_id = ?) OR (blocker_id = ? AND blocked_id = ?)",
			viewerID, targetID, targetID, viewerID).
		Limit(1).
		Scan(&exists).Error; err != nil {
		return false, err
	}
	r.cache.Fill(ctx, key, exists, r.ttl)
	return exists, nil
}

func (r *userBlockRepository) BlockedAmong(userID uint, people []uint) ([]uint, error) {
	var blocked []uint
	if len(people) == 0 {
		return blocked, nil
	}
	err := r.readDB.Raw(`SELECT blocked_id FROM user_blocks WHERE blocker_id = @user AND blocked_id IN @people
		UNION SELECT blocker_id FROM user_blocks WHERE blocked_id = @user AND blocker_id IN @people`,
		map[string]any{"user": userID, "people": people}).Scan(&blocked).Error
	return blocked, err
}

func (r *userBlockRepository) BlocksUser(blockerID, blockedID uint) (bool, error) {
	var exists bool
	if err := r.readDB.Model(&userblockmodel.UserBlock{}).
		Select("1").
		Where("blocker_id = ? AND blocked_id = ?", blockerID, blockedID).
		Limit(1).
		Scan(&exists).Error; err != nil {
		return false, err
	}
	return exists, nil
}

func (r *userBlockRepository) GetBlockedIDs(userID uint) ([]uint, error) {
	var ids []uint
	if err := r.readDB.Model(&userblockmodel.UserBlock{}).
		Where("blocker_id = ?", userID).
		Order("created_at DESC, blocked_id").
		Pluck("blocked_id", &ids).Error; err != nil {
		return nil, err
	}
	return ids, nil
}
