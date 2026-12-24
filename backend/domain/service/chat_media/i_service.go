package chatmediasvciface

import (
	"context"
	"mime/multipart"

	chatmediamodel "github.com/sunibgram/domain/model/chat_media"
)

type IChatMediaService interface {
	Upload(ctx context.Context, chatID, senderID uint, files []*multipart.FileHeader) ([]chatmediamodel.ChatMedia, error)
	GetByChatIDs(chatIDs []uint) ([]chatmediamodel.ChatMedia, error)
	GetURL(objectName string) string
	GeneratePresignedURL(ctx context.Context, objectName string) (string, error)
}
