package chatroommodel

import (
	"fmt"
	"time"
)

// MaxMembers is the most people in one group.
const MaxMembers = 100

type ChatRoomType string

const (
	ChatRoomTypePrivate ChatRoomType = "private"
	ChatRoomTypeGroup   ChatRoomType = "group"
)

type ChatRoom struct {
	RoomID       uint         `gorm:"primaryKey;autoIncrement"`
	Name         *string      `gorm:"type:varchar(100)"`
	Description  *string      `gorm:"type:text"`
	AvatarURL    *string      `gorm:"type:varchar(500)"`
	Type         ChatRoomType `gorm:"type:varchar(10);not null"`
	MemberCount  int          `gorm:"not null;default:0"`
	EncryptedKey *string      `gorm:"type:text"`
	PairKey      *string      `gorm:"type:varchar(41)"`
	CreatedAt    time.Time
	UpdatedAt    time.Time
}

// PairKey names the private room of two people, whoever starts it.
func PairKey(a, b uint) string {
	return fmt.Sprintf("%d:%d", min(a, b), max(a, b))
}
