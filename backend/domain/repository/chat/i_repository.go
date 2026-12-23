package chatrepoiface

import chatmodel "github.com/sunibgram/domain/model/chat"

type IChatRepository interface {
	Save(chat *chatmodel.Chat) error
	// FindByRoomID returns the newest messages older than before. Zero starts at the newest.
	FindByRoomID(roomID, before uint, limit int) ([]chatmodel.Chat, error)
	FindByID(id uint) (*chatmodel.Chat, error)
	SoftDelete(id uint) error
	Delete(id uint) error
	UpdateMessage(chatID uint, message string) error
}
