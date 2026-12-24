package chatroommembermodel

import (
	"time"

	chatroommodel "github.com/sunibgram/domain/model/chat_room"
	usermodel "github.com/sunibgram/domain/model/user"
)

type ChatRoomMember struct {
	RoomID         uint                   `gorm:"primaryKey;autoIncrement:false"`
	Room           chatroommodel.ChatRoom `gorm:"foreignKey:RoomID;references:RoomID;constraint:OnUpdate:NO ACTION,OnDelete:CASCADE"`
	UserID         uint                   `gorm:"primaryKey;autoIncrement:false"`
	User           usermodel.User         `gorm:"foreignKey:UserID;references:UserID;constraint:OnUpdate:NO ACTION,OnDelete:CASCADE"`
	JoinedAt       time.Time
	IsMuted        bool `gorm:"not null;default:false"`
	LastReadChatID uint `gorm:"not null;default:0"`
	LastReadAt     *time.Time
}
