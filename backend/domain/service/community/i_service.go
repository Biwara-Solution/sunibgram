package communitysvciface

import (
	"context"
	"mime/multipart"

	"github.com/google/uuid"

	communitymodel "github.com/sunibgram/domain/model/community"
	communitymembermodel "github.com/sunibgram/domain/model/community_member"
	communityrulemodel "github.com/sunibgram/domain/model/community_rule"
)

type ICommunityService interface {
	Create(ctx context.Context, userID uint, name, description string, rules []string, categoryID *uuid.UUID, visibility communitymodel.CommunityVisibility, banner *multipart.FileHeader) (*communitymodel.Community, []communityrulemodel.CommunityRule, error)
	Update(ctx context.Context, id, userID uint, name, description string, keepRuleIDs []uint, newRules []string, categoryID *uuid.UUID, visibility communitymodel.CommunityVisibility, banner *multipart.FileHeader, clearBanner, confirmPublic bool) (*communitymodel.Community, []communityrulemodel.CommunityRule, error)
	Delete(ctx context.Context, id, userID uint) error
	GetByID(id uint) (*communitymodel.Community, error)
	// GetMembership says what the person is in the community, and whether their request to join is
	// waiting or an admin banned them. The role is empty for someone who is not a member.
	GetMembership(communityID, userID uint) (role communitymembermodel.CommunityMemberRole, requested, banned bool, err error)
	GetURL(objectName string) string
}
