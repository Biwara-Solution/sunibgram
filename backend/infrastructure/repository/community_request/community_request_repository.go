package communityrequestrepo

import (
	"context"
	"errors"
	"fmt"

	"gorm.io/gorm"

	communityrequestmodel "github.com/sunibgram/domain/model/community_request"
	communityrequestrepoiface "github.com/sunibgram/domain/repository/community_request"
	"github.com/sunibgram/infrastructure/cache"
	infrarepoShared "github.com/sunibgram/infrastructure/repository/_shared"
)

type communityRequestRepository struct {
	writeDB *gorm.DB
	readDB  *gorm.DB
	cache   *cache.Cache
}

func NewCommunityRequestRepository(writeDB, readDB *gorm.DB, c *cache.Cache) communityrequestrepoiface.ICommunityRequestRepository {
	return &communityRequestRepository{writeDB: writeDB, readDB: readDB, cache: c}
}

func communityRequestsKey(communityID uint, page, limit int) string {
	return fmt.Sprintf("community:requests:%d:page:%d:limit:%d", communityID, page, limit)
}

type cachedCommunityRequests struct {
	Requests []communityrequestmodel.CommunityRequest
	Total    int64
}

func (r *communityRequestRepository) Save(req *communityrequestmodel.CommunityRequest) error {
	if err := r.writeDB.Save(req).Error; err != nil {
		return err
	}
	r.forget(req.CommunityID, req.UserID)
	return nil
}

func (r *communityRequestRepository) FindRequest(communityID, userID uint) (*communityrequestmodel.CommunityRequest, error) {
	var req communityrequestmodel.CommunityRequest
	if err := r.readDB.Where("community_id = ? AND user_id = ?", communityID, userID).First(&req).Error; err != nil {
		return nil, err
	}
	return &req, nil
}

func (r *communityRequestRepository) UpdateStatus(communityID, userID uint, status communityrequestmodel.CommunityRequestStatus) error {
	if err := r.writeDB.Model(&communityrequestmodel.CommunityRequest{}).
		Where("community_id = ? AND user_id = ?", communityID, userID).
		UpdateColumn("status", status).Error; err != nil {
		return err
	}
	r.forget(communityID, userID)
	return nil
}

func (r *communityRequestRepository) Delete(communityID, userID uint) error {
	result := r.writeDB.Delete(&communityrequestmodel.CommunityRequest{}, "community_id = ? AND user_id = ?", communityID, userID)
	if result.RowsAffected == 0 {
		return errors.New("request not found")
	}
	if result.Error != nil {
		return result.Error
	}
	r.forget(communityID, userID)
	return nil
}

func (r *communityRequestRepository) FindPending(communityID uint, page, limit int) ([]communityrequestmodel.CommunityRequest, int64, error) {
	ctx := context.Background()
	key := communityRequestsKey(communityID, page, limit)
	var result cachedCommunityRequests
	if r.cache != nil {
		if err := r.cache.Get(ctx, key, &result); err == nil {
			return result.Requests, result.Total, nil
		}
	}

	var requests []communityrequestmodel.CommunityRequest
	var total int64
	r.readDB.Model(&communityrequestmodel.CommunityRequest{}).
		Where("community_id = ? AND status = ?", communityID, communityrequestmodel.CommunityRequestStatusPending).
		Count(&total)
	offset := (page - 1) * limit
	if err := r.readDB.Preload("User").
		Where("community_id = ? AND status = ?", communityID, communityrequestmodel.CommunityRequestStatusPending).
		Order("created_at ASC").
		Offset(offset).Limit(limit).
		Find(&requests).Error; err != nil {
		return nil, 0, err
	}
	if r.cache != nil {
		result = cachedCommunityRequests{Requests: requests, Total: total}
		if err := r.cache.Set(ctx, key, result, cache.DefaultTTL); err == nil {
			r.cache.RegisterCacheKey(ctx, infrarepoShared.CommunityRequestsTag(communityID), key)
			r.cache.RegisterCacheKey(ctx, infrarepoShared.CommunityRequestsGlobalTag(), key)
		}
	}
	return requests, total, nil
}

// forget drops the request list of the community, and the search pages that tell this person whether they asked.
func (r *communityRequestRepository) forget(communityID, userID uint) {
	if r.cache == nil {
		return
	}
	ctx := context.Background()
	_ = r.cache.InvalidateTag(ctx, infrarepoShared.CommunityRequestsTag(communityID))
	infrarepoShared.ForgetExploreOf(ctx, r.cache, userID)
}
