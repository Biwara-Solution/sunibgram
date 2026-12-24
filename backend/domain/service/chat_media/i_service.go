package chatmediasvciface

import (
	"context"
	"mime/multipart"

	chatmediamodel "github.com/sunibgram/domain/model/chat_media"
)

type IChatMediaService interface {
	// Upload stores the files of a new message, before the message itself. Drop them when it is not saved.
	Upload(ctx context.Context, files []*multipart.FileHeader) ([]chatmediamodel.ChatMedia, error)
	Drop(ctx context.Context, media []chatmediamodel.ChatMedia)
	GetByChatIDs(chatIDs []uint) ([]chatmediamodel.ChatMedia, error)
	GetURL(objectName string) string
	GeneratePresignedURL(ctx context.Context, objectName string) (string, error)
	// SmallPresignedURL is for the box in the conversation. It has the full file when there is no copy.
	SmallPresignedURL(ctx context.Context, objectName string) (string, error)
}
