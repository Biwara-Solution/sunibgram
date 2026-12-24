package chatrepo

import (
	"time"

	"gorm.io/gorm"

	chatmodel "github.com/sunibgram/domain/model/chat"
	chatmediamodel "github.com/sunibgram/domain/model/chat_media"
	chatreactionmodel "github.com/sunibgram/domain/model/chat_reaction"
	chatroommodel "github.com/sunibgram/domain/model/chat_room"
	chatroommembermodel "github.com/sunibgram/domain/model/chat_room_member"
	chatrepoiface "github.com/sunibgram/domain/repository/chat"
	infrarepoShared "github.com/sunibgram/infrastructure/repository/_shared"
)

type ChatRepository struct {
	writeDB *gorm.DB
	readDB  *gorm.DB
}

func NewChatRepository(writeDB, readDB *gorm.DB) chatrepoiface.IChatRepository {
	return &ChatRepository{writeDB: writeDB, readDB: readDB}
}

func chatSenderColumns(db *gorm.DB) *gorm.DB {
	return infrarepoShared.WithoutLeaving(db.Select("user_id, user_name, name"))
}

func withDetails(db *gorm.DB) *gorm.DB {
	return db.Preload("Sender", chatSenderColumns).Preload("ReplyTo.Sender", chatSenderColumns).
		Preload("SharedThread", infrarepoShared.NotLeaving("threads.user_id")).
		Preload("SharedThread.User", chatSenderColumns).Preload("SharedThread.Community")
}

// Save also moves the room to the top of the list and counts the message as read by its sender.
func (r *ChatRepository) Save(chat *chatmodel.Chat, media ...chatmediamodel.ChatMedia) error {
	return r.writeDB.Transaction(func(tx *gorm.DB) error {
		if err := tx.Create(chat).Error; err != nil {
			return err
		}
		if len(media) > 0 {
			for i := range media {
				media[i].ChatID = chat.ChatID
			}
			if err := tx.Create(&media).Error; err != nil {
				return err
			}
		}
		// Read before the room is locked, so the others in a busy room do not wait for it.
		if err := withDetails(tx).First(chat, chat.ChatID).Error; err != nil {
			return err
		}
		if err := tx.Model(&chatroommodel.ChatRoom{}).
			Where("room_id = ?", chat.RoomID).
			Update("updated_at", time.Now()).Error; err != nil {
			return err
		}
		return tx.Model(&chatroommembermodel.ChatRoomMember{}).
			Where("room_id = ? AND user_id = ?", chat.RoomID, chat.SenderID).
			UpdateColumn("last_read_chat_id", chat.ChatID).Error
	})
}

// FindByRoomID keeps deleted messages, so a conversation still makes sense. The service empties them.
func (r *ChatRepository) FindByRoomID(roomID, before uint, limit int) ([]chatmodel.Chat, error) {
	q := withDetails(r.readDB).Where("room_id = ?", roomID)
	if before > 0 {
		q = q.Where("chat_id < ?", before)
	}
	var chats []chatmodel.Chat
	err := q.Order("chat_id DESC").Limit(limit).Find(&chats).Error
	return chats, err
}

func (r *ChatRepository) FindByID(id uint) (*chatmodel.Chat, error) {
	var chat chatmodel.Chat
	err := withDetails(r.readDB).Where("deleted_at IS NULL").First(&chat, id).Error
	return &chat, err
}

// SoftDelete keeps the row, so a conversation still makes sense, and nothing of what was in it.
func (r *ChatRepository) SoftDelete(id uint) error {
	return r.writeDB.Transaction(func(tx *gorm.DB) error {
		for _, content := range []any{&chatmediamodel.ChatMedia{}, &chatreactionmodel.ChatReaction{}} {
			if err := tx.Where("chat_id = ?", id).Delete(content).Error; err != nil {
				return err
			}
		}
		return tx.Model(&chatmodel.Chat{}).Where("chat_id = ?", id).
			Updates(map[string]any{"deleted_at": time.Now(), "message": nil, "gif_url": nil, "shared_thread_id": nil}).Error
	})
}

func (r *ChatRepository) Delete(id uint) error {
	return r.writeDB.Delete(&chatmodel.Chat{}, "chat_id = ?", id).Error
}

func (r *ChatRepository) UpdateMessage(chatID uint, message string) error {
	now := time.Now()
	return r.writeDB.Model(&chatmodel.Chat{}).
		Where("chat_id = ? AND deleted_at IS NULL", chatID).
		Updates(map[string]any{"message": message, "is_edited": true, "edited_at": &now}).Error
}
