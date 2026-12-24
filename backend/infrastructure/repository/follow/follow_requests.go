package followrepo

import (
	"context"
	"errors"

	"gorm.io/gorm"

	usermodel "github.com/sunibgram/domain/model/user"
	infrarepoShared "github.com/sunibgram/infrastructure/repository/_shared"
)

func (r *followRepository) Request(requesterID, targetID uint) (bool, error) {
	if requesterID == targetID {
		return false, errors.New("cannot follow yourself")
	}
	result := r.writeDB.Exec(`
		INSERT INTO follow_requests (target_id, requester_id)
		SELECT ?, ? WHERE NOT EXISTS (
			SELECT 1 FROM user_relationships WHERE follower_id = ? AND following_id = ?)
		ON CONFLICT DO NOTHING`, targetID, requesterID, requesterID, targetID)
	return result.RowsAffected > 0, result.Error
}

func (r *followRepository) AcceptRequest(targetID, requesterID uint) error {
	return r.follow(requesterID, targetID, true)
}

// takeRequest deletes a waiting request and reports whether there was one.
func takeRequest(db *gorm.DB, requesterID, targetID uint) (bool, error) {
	result := db.Exec("DELETE FROM follow_requests WHERE target_id = ? AND requester_id = ?", targetID, requesterID)
	return result.RowsAffected > 0, result.Error
}

func (r *followRepository) DropRequest(requesterID, targetID uint) error {
	found, err := takeRequest(r.writeDB, requesterID, targetID)
	if err == nil && !found {
		err = errors.New("request not found")
	}
	return err
}

func (r *followRepository) Requests(targetID uint, page, limit int) ([]usermodel.User, int64, error) {
	var total int64
	if err := r.writeDB.Table("follow_requests").Where("target_id = ?", targetID).Where(infrarepoShared.NotLeaving("requester_id")).Count(&total).Error; err != nil {
		return nil, 0, err
	}
	var users []usermodel.User
	err := r.writeDB.Model(&usermodel.User{}).
		Joins("JOIN follow_requests q ON q.requester_id = users.user_id AND q.target_id = ?", targetID).
		Where("users.delete_after IS NULL").
		Order("q.created_at DESC, q.requester_id").
		Offset((page - 1) * limit).Limit(limit).
		Find(&users).Error
	return users, total, err
}

func (r *followRepository) RequestedIDs(requesterID uint) ([]uint, error) {
	ids := []uint{}
	err := r.writeDB.Table("follow_requests").Where("requester_id = ?", requesterID).Pluck("target_id", &ids).Error
	return ids, err
}

func (r *followRepository) RequesterIDs(targetID uint) ([]uint, error) {
	ids := []uint{}
	err := r.writeDB.Table("follow_requests").Where("target_id = ?", targetID).Pluck("requester_id", &ids).Error
	return ids, err
}

func (r *followRepository) FollowersAmong(ctx context.Context, userID uint, ids []uint) (map[uint]bool, error) {
	found := make(map[uint]bool, len(ids))
	if len(ids) == 0 {
		return found, nil
	}
	var followers []uint
	err := r.readDB.WithContext(ctx).Table("user_relationships").
		Where("following_id = ? AND follower_id IN ?", userID, ids).Pluck("follower_id", &followers).Error
	for _, id := range followers {
		found[id] = true
	}
	return found, err
}

func (r *followRepository) FollowedByNames(viewerID, targetID uint, limit int) ([]string, error) {
	names := []string{}
	err := r.readDB.Raw(`
		SELECT u.user_name FROM user_relationships them
		JOIN user_relationships mine ON mine.following_id = them.follower_id AND mine.follower_id = ?
		JOIN users u ON u.user_id = them.follower_id
		WHERE them.following_id = ? AND them.follower_id <> ? AND u.delete_after IS NULL
		ORDER BY them.created_at DESC LIMIT ?`, viewerID, targetID, viewerID, limit).Scan(&names).Error
	return names, err
}
