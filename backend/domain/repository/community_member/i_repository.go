package communitymemberrepoiface

import (
	"context"

	communitymembermodel "github.com/sunibgram/domain/model/community_member"
)

type ICommunityMemberRepository interface {
	// Save adds a person. A request to join from the same person is done with it. It refuses someone
	// who is banned.
	Save(member *communitymembermodel.CommunityMember) error
	FindMember(communityID, userID uint) (*communitymembermodel.CommunityMember, error)
	// FindPeople lists members, admins first and then by the day they joined. An empty role or query
	// matches everyone. People in a block with the viewer are left out, unless withBlocked is true.
	FindPeople(ctx context.Context, communityID, viewerID uint, role communitymembermodel.CommunityMemberRole, query string, withBlocked bool, page, limit int) ([]communitymembermodel.Person, error)
	AdminIDs(communityID uint) ([]uint, error)
	// Delete and UpdateRole refuse to leave a community without an admin.
	Delete(communityID, userID uint) error
	UpdateRole(communityID, userID uint, role communitymembermodel.CommunityMemberRole) error
	// Ban removes a person and keeps them out. It refuses an admin.
	Ban(communityID, userID, adminID uint, reason string) error
	LiftBan(communityID, userID uint) error
	IsBanned(communityID, userID uint) (bool, error)
	// Among says which of the people are members and which are banned.
	Among(communityID uint, people []uint) (members, banned []uint, err error)
	// FindBanned lists banned people, the newest ban first.
	FindBanned(ctx context.Context, communityID uint, page, limit int) ([]communitymembermodel.BannedPerson, error)
}
