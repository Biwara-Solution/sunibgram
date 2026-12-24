package communityactionconfirmationmodel

import "time"

type ActionType string

const (
	ActionDeleteCommunity ActionType = "DELETE_COMMUNITY"
)

type CommunityActionConfirmation struct {
	ID            uint `gorm:"primaryKey;autoIncrement"`
	CommunityID   uint `gorm:"not null"`
	ActorUserID   uint `gorm:"not null"`
	TargetUserID  *uint
	Type          ActionType `gorm:"type:varchar(32);not null"`
	CommunityName string     `gorm:"type:varchar(120)"`
	CreatedAt     time.Time
}

func (CommunityActionConfirmation) TableName() string {
	return "community_action_confirmations"
}
