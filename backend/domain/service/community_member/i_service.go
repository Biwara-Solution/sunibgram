package communitymembersvciface

import (
	"context"

	communitymembermodel "github.com/sunibgram/domain/model/community_member"
)

type ICommunityMemberService interface {
	Join(ctx context.Context, communityID, userID uint) error
	Leave(ctx context.Context, communityID, userID uint) error
	// GetPeople lists the members. Only members see the people of a private community, but everyone
	// sees who its admins are.
	GetPeople(ctx context.Context, communityID, viewerID uint, role communitymembermodel.CommunityMemberRole, query string, page, limit int) ([]communitymembermodel.Person, error)
	RemoveMember(ctx context.Context, communityID, actorUserID, targetUserID uint) error
	UpdateRole(ctx context.Context, communityID, actorUserID, targetUserID uint, role communitymembermodel.CommunityMemberRole) error
}
