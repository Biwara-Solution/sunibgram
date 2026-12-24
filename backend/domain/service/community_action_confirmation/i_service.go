package communityactionconfirmationsvciface

import "context"

type ICommunityActionConfirmationService interface {
	RecordCommunityDeletion(ctx context.Context, communityID, actorUserID uint, communityName string) error
}
