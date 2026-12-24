package communitymemberrepoiface

import (
	"context"

	"gorm.io/gorm"

	communitymembermodel "github.com/sunibgram/domain/model/community_member"
)

type ICommunityMemberRepository interface {
	// Save adds a person. A request to join from the same person is done with it.
	Save(member *communitymembermodel.CommunityMember) error
	SaveWithTx(tx *gorm.DB, member *communitymembermodel.CommunityMember) error
	FindMember(communityID, userID uint) (*communitymembermodel.CommunityMember, error)
	// FindPeople lists members, admins first and then by the day they joined. An empty role or query
	// matches everyone. People in a block with the viewer are left out, unless withBlocked is true.
	FindPeople(ctx context.Context, communityID, viewerID uint, role communitymembermodel.CommunityMemberRole, query string, withBlocked bool, page, limit int) ([]communitymembermodel.Person, error)
	AdminIDs(communityID uint) ([]uint, error)
	// Delete and UpdateRole refuse to leave a community without an admin.
	Delete(communityID, userID uint) error
	UpdateRole(communityID, userID uint, role communitymembermodel.CommunityMemberRole) error
}
