package threadpollsvciface

import (
	"context"
	"mime/multipart"

	threadpollmodel "github.com/sunibgram/domain/model/thread_poll"
)

type CreatePollInput struct {
	Question        string
	Labels          []string
	Images          []*multipart.FileHeader
	DurationSeconds int
}

type IThreadPollService interface {
	// Prepare checks the poll of a new post and stores its pictures. Drop them when the post is not saved.
	Prepare(ctx context.Context, input CreatePollInput) (*threadpollmodel.ThreadPoll, error)
	Drop(ctx context.Context, poll *threadpollmodel.ThreadPoll)
	GetByThreadID(threadID, requesterID uint) (*threadpollmodel.ThreadPoll, *uint, error)
	GetForThreads(threadIDs []uint, requesterID uint) (map[uint]*threadpollmodel.ThreadPoll, map[uint]uint, error)
	Vote(ctx context.Context, threadID, optionID, userID uint) (*threadpollmodel.ThreadPoll, *uint, error)
	GetImageURL(objectName string) string
}
