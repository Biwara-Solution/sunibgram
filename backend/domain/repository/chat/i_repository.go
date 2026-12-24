package chatrepoiface

import (
	chatmodel "github.com/sunibgram/domain/model/chat"
	chatmediamodel "github.com/sunibgram/domain/model/chat_media"
)

type IChatRepository interface {
	// Save also stores the files of the message.
	Save(chat *chatmodel.Chat, media ...chatmediamodel.ChatMedia) error
	// FindByRoomID returns the newest messages older than before. Zero starts at the newest.
	FindByRoomID(roomID, before uint, limit int) ([]chatmodel.Chat, error)
	FindByID(id uint) (*chatmodel.Chat, error)
	SoftDelete(id uint) error
	Delete(id uint) error
	UpdateMessage(chatID uint, message string) error
}
