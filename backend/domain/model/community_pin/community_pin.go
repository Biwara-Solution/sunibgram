package communitypinmodel

import "time"

type UserCommunityPin struct {
	UserID      uint `gorm:"primaryKey;autoIncrement:false"`
	CommunityID uint `gorm:"primaryKey;autoIncrement:false"`
	CreatedAt   time.Time
}
