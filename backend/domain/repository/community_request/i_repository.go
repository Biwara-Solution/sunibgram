package communityrequestrepoiface

import (
	"context"

	communityrequestmodel "github.com/sunibgram/domain/model/community_request"
)

type ICommunityRequestRepository interface {
	// Ask saves a request. Someone who was declined before can ask again.
	Ask(communityID, userID uint) error
	IsPending(communityID, userID uint) (bool, error)
	Decline(communityID, userID uint) error
	Cancel(communityID, userID uint) error
	// FindPending lists the newest requests that wait for an answer.
	FindPending(ctx context.Context, communityID uint) ([]communityrequestmodel.PendingRequest, error)
}
