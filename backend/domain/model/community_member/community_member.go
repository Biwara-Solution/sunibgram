package communitymembermodel

import "time"

type CommunityMemberRole string

const (
	CommunityMemberRoleMember CommunityMemberRole = "MEMBER"
	CommunityMemberRoleAdmin  CommunityMemberRole = "ADMIN"
)

type CommunityMember struct {
	CommunityID uint                `gorm:"primaryKey;autoIncrement:false"`
	UserID      uint                `gorm:"primaryKey;autoIncrement:false"`
	Role        CommunityMemberRole `gorm:"type:varchar(12);not null;default:'MEMBER'"`
	JoinedAt    time.Time
	AdminSince  *time.Time
}
