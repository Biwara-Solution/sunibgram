package communitymembermodel

import "time"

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
