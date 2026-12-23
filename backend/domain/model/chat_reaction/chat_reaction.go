package chatreactionmodel

import "time"

type ChatReaction struct {
	ReactionID uint   `gorm:"primaryKey;autoIncrement"`
	ChatID     uint   `gorm:"not null"`
	UserID     uint   `gorm:"not null"`
	Emoji      string `gorm:"type:varchar(32);not null"`
	CreatedAt  time.Time
}
