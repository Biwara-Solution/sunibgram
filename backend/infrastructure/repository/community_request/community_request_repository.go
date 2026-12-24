package communityrequestrepo

import (
	"context"
	"errors"

	"gorm.io/gorm"

	communityrequestmodel "github.com/sunibgram/domain/model/community_request"
	communityrequestrepoiface "github.com/sunibgram/domain/repository/community_request"
	"github.com/sunibgram/infrastructure/cache"
	infrarepoShared "github.com/sunibgram/infrastructure/repository/_shared"
)

// shortcut: an admin sees the newest 100 requests, and the next ones after answering these. Page the
// list when communities get more than that at once.
const pendingMax = 100

type communityRequestRepository struct {
	writeDB *gorm.DB
	readDB  *gorm.DB
	cache   *cache.Cache
}

func NewCommunityRequestRepository(writeDB, readDB *gorm.DB, c *cache.Cache) communityrequestrepoiface.ICommunityRequestRepository {
	return &communityRequestRepository{writeDB: writeDB, readDB: readDB, cache: c}
}

func (r *communityRequestRepository) Ask(communityID, userID uint) error {
	result := r.writeDB.Exec(`INSERT INTO community_requests (community_id, user_id, status, created_at, updated_at)
		VALUES (?, ?, 'PENDING', now(), now())
		ON CONFLICT (community_id, user_id) DO UPDATE SET status = 'PENDING', created_at = now(), updated_at = now()
		WHERE community_requests.status <> 'PENDING'`, communityID, userID)
	if result.Error != nil {
		return result.Error
	}
	if result.RowsAffected == 0 {
		return errors.New("request already pending")
	}
	r.forget(userID)
	return nil
}

func (r *communityRequestRepository) IsPending(communityID, userID uint) (bool, error) {
	var found bool
	err := r.readDB.Raw("SELECT EXISTS (SELECT 1 FROM community_requests WHERE community_id = ? AND user_id = ? AND status = 'PENDING')",
		communityID, userID).Scan(&found).Error
	return found, err
}

func (r *communityRequestRepository) Decline(communityID, userID uint) error {
	return r.answer(userID, r.writeDB.Exec("UPDATE community_requests SET status = 'DECLINED', updated_at = now() WHERE community_id = ? AND user_id = ? AND status = 'PENDING'", communityID, userID))
}

func (r *communityRequestRepository) Cancel(communityID, userID uint) error {
	return r.answer(userID, r.writeDB.Exec("DELETE FROM community_requests WHERE community_id = ? AND user_id = ? AND status = 'PENDING'", communityID, userID))
}

func (r *communityRequestRepository) answer(userID uint, result *gorm.DB) error {
	if result.Error != nil {
		return result.Error
	}
	if result.RowsAffected == 0 {
		return errors.New("request not found")
	}
	r.forget(userID)
	return nil
}

func (r *communityRequestRepository) FindPending(ctx context.Context, communityID uint) ([]communityrequestmodel.PendingRequest, error) {
	requests := []communityrequestmodel.PendingRequest{}
	err := r.readDB.WithContext(ctx).Raw(`SELECT users.user_id, users.user_name AS username, users.name, q.created_at,
			COALESCE(p.avatar_object_name, '') AS avatar_object_name, `+infrarepoShared.FacultyNameColumn+`
		FROM community_requests q JOIN users ON users.user_id = q.user_id
		LEFT JOIN user_profiles p ON p.user_id = q.user_id
		WHERE q.community_id = ? AND q.status = 'PENDING' AND users.delete_after IS NULL
		ORDER BY q.created_at DESC, q.user_id LIMIT ?`, communityID, pendingMax).Scan(&requests).Error
	return requests, err
}

// forget drops the lists that tell this person whether they asked.
func (r *communityRequestRepository) forget(userID uint) {
	infrarepoShared.ForgetExploreOf(context.Background(), r.cache, userID)
}
