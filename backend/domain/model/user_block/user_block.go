package userblockmodel

import "time"

type UserBlock struct {
	BlockerID uint `gorm:"primaryKey;autoIncrement:false"`
	BlockedID uint `gorm:"primaryKey;autoIncrement:false"`
	CreatedAt time.Time
}
