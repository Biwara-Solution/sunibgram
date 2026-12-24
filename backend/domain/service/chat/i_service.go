package chatsvciface

import (
	"context"
	"time"

	chatmodel "github.com/sunibgram/domain/model/chat"
)

// MessagePage holds messages newest first. Every member has read the messages up to and
// including ReadUpTo, and someone else last read at ReadAt. NextCursor is empty when there are no older messages.
type MessagePage struct {
	Chats      []chatmodel.Chat
	ReadUpTo   uint
	ReadAt     *time.Time
	NextCursor string
}

type IChatService interface {
	Send(ctx context.Context, roomID, senderID uint, message *string, gifURL *string, replyToID *uint, sharedThreadID *uint) (*chatmodel.Chat, error)
	GetByID(ctx context.Context, chatID uint) (*chatmodel.Chat, error)
	GetMessages(roomID, userID uint, cursor string, limit int) (*MessagePage, error)
	Unsend(ctx context.Context, chatID, senderID uint) error
	Delete(ctx context.Context, chatID uint) error
	UpdateMessage(ctx context.Context, chatID, senderID uint, message string) error
	// MarkRead moves the reader forward to chatID, never back. changed is false when nothing moved.
	MarkRead(roomID, userID, chatID uint) (readUpTo uint, changed bool, err error)
}
