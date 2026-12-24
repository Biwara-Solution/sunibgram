package threadmediasvciface

import (
	"context"
	"mime/multipart"

	threadmediamodel "github.com/sunibgram/domain/model/thread_media"
)

type IThreadMediaService interface {
	// Upload stores the files of a new post, before the post itself. Drop them when it is not saved.
	Upload(ctx context.Context, files []*multipart.FileHeader) ([]threadmediamodel.ThreadMedia, error)
	Drop(ctx context.Context, media []threadmediamodel.ThreadMedia)
	GetByThreadID(threadID uint) ([]threadmediamodel.ThreadMedia, error)
	GetByThreadIDs(threadIDs []uint) ([]threadmediamodel.ThreadMedia, error)
	UpdateGranular(ctx context.Context, threadID, userID uint, keepIDs []uint, files []*multipart.FileHeader) error
	Delete(ctx context.Context, threadID, userID uint, mediaIDs []uint) error
	GetURL(objectName string) string
}
