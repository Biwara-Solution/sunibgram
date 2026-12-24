package chatmodel

import (
	"errors"
	"net/url"
	"strings"
	"time"
	"unicode/utf8"

	chatroommodel "github.com/sunibgram/domain/model/chat_room"
	threadmodel "github.com/sunibgram/domain/model/thread"
	usermodel "github.com/sunibgram/domain/model/user"
)

func ValidateGifURL(raw string) error {
	u, err := url.ParseRequestURI(raw)
	if err != nil || u.Scheme != "https" {
		return errors.New("gif_url must be a valid HTTPS URL")
	}
	host := strings.ToLower(u.Hostname())
	if host == "klipy.com" || strings.HasSuffix(host, ".klipy.com") {
		return nil
	}
	return errors.New("gif_url must be from Klipy")
}

type Chat struct {
	ChatID         uint                   `gorm:"primaryKey;autoIncrement"`
	RoomID         uint                   `gorm:"not null"`
	Room           chatroommodel.ChatRoom `gorm:"foreignKey:RoomID;references:RoomID;constraint:OnUpdate:NO ACTION,OnDelete:NO ACTION"`
	SenderID       uint                   `gorm:"not null"`
	Sender         usermodel.User         `gorm:"foreignKey:SenderID;references:UserID;constraint:OnUpdate:NO ACTION,OnDelete:NO ACTION"`
	ReplyToID      *uint
	ReplyTo        *Chat   `gorm:"foreignKey:ReplyToID;references:ChatID"`
	Message        *string `gorm:"type:text"`
	GifURL         *string `gorm:"type:text"`
	SharedThreadID *uint
	SharedThread   *threadmodel.Thread `gorm:"foreignKey:SharedThreadID;references:ThreadID;constraint:OnUpdate:NO ACTION,OnDelete:SET NULL"`
	IsEdited       bool                `gorm:"not null;default:false"`
	EditedAt       *time.Time
	DeletedAt      *time.Time
	CreatedAt      time.Time
}

// ValidateMessage takes a message without the spaces around it.
func ValidateMessage(message string) error {
	if utf8.RuneCountInString(message) > 5000 {
		return errors.New("message must be 5000 characters or less")
	}
	return nil
}
