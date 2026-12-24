package communitymembermodel

import "time"

// BannedMessage is the answer to a banned person who joins, asks to join or posts.
const BannedMessage = "forbidden: you are banned from this community"

// MaxBanReason is how many characters the reason of a ban has at most.
const MaxBanReason = 200

// BannedPerson is one row in the list of banned people.
type BannedPerson struct {
	UserID           uint
	Username         string
	AvatarObjectName string
	FacultyName      string
	Reason           string
	CreatedAt        time.Time
	// BannedBy is empty when that admin deleted their account.
	BannedBy   uint
	BannedName string
}

// Person is one row in a list of members.
type Person struct {
	UserID           uint
	Username         string
	Name             string
	AvatarObjectName string
	FacultyName      string
	Role             CommunityMemberRole
	JoinedAt         time.Time
	AdminSince       *time.Time
	IsFollowing      bool
	CanManage        bool `gorm:"-"`
}

func (m CommunityMember) IsAdmin() bool {
	return m.Role == CommunityMemberRoleAdmin
}

// CanManage says whether m may remove the other person or change their role. An admin manages every
// member, and those who became an admin later. So a new admin cannot push out the one who started it.
func (m CommunityMember) CanManage(userID uint, role CommunityMemberRole, adminSince *time.Time) bool {
	if !m.IsAdmin() || m.UserID == userID {
		return false
	}
	return role != CommunityMemberRoleAdmin ||
		(m.AdminSince != nil && adminSince != nil && m.AdminSince.Before(*adminSince))
}
