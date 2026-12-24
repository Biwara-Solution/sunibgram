package threadrepoiface

import (
	"context"

	threadmodel "github.com/sunibgram/domain/model/thread"
	threadmediamodel "github.com/sunibgram/domain/model/thread_media"
	threadpollmodel "github.com/sunibgram/domain/model/thread_poll"
)

type IThreadRepository interface {
	Save(thread *threadmodel.Thread) error
	SaveWith(thread *threadmodel.Thread, media []threadmediamodel.ThreadMedia, poll *threadpollmodel.ThreadPoll) error
	Update(thread *threadmodel.Thread) error
	UpdateReplyPermission(threadID uint, replyPermission threadmodel.ReplyPermission) error
	Delete(id uint) error
	// LeaveCommunity takes a post, its replies and its reposts out of their community.
	LeaveCommunity(id uint) error
	IncrementShareCount(threadID uint) error
	// CountMessageReply counts an answer that its author got as a message.
	CountMessageReply(threadID uint) error
	Archive(threadID uint) error
	Restore(threadID uint) error
	// CountOld counts the posts that ArchiveOld would archive after this number of days.
	CountOld(ctx context.Context, userID uint, days int) (int64, error)
	// ArchiveOld archives posts by the age their author chose. A user of 0 means everyone.
	ArchiveOld(ctx context.Context, userID uint) error

	// These two do not check who may see the post.
	FindByID(id uint) (*threadmodel.Thread, error)
	FindByIDs(ids []uint) ([]threadmodel.Thread, error)

	CanSee(viewerID, threadID uint) (bool, error)
	VisibleIDs(viewerID uint, threadIDs []uint) ([]uint, error)
	FindVisible(viewerID, threadID uint) (*threadmodel.Thread, error)
	// WhyHidden explains a post that FindVisible did not find. Nil when there is nothing to explain.
	WhyHidden(viewerID, threadID uint) (*threadmodel.HiddenError, error)
	List(ctx context.Context, viewerID uint, filter threadmodel.ListFilter, cursor string, limit int) (*threadmodel.Page, error)
	ForYou(ctx context.Context, viewerID uint, cursor string, limit int) (*threadmodel.Page, error)
	FindAround(ctx context.Context, viewerID, threadID uint) (*threadmodel.Page, error)
	CountQuotes(ctx context.Context, viewerID, threadID uint) (int64, error)
	ViewerFlags(ctx context.Context, viewerID uint, threadIDs []uint) (map[uint]threadmodel.ViewerFlags, error)
	CountNew(ctx context.Context, viewerID, sinceID uint) (int64, error)
	LastID(ctx context.Context) (uint, error)
	MarkSeen(ctx context.Context, viewerID uint, seen []threadmodel.SeenPost) error
	// CountViews adds what MarkSeen saved to the counters. Only one may run at a time, as a job.
	CountViews(ctx context.Context) error
	// MarkVisit counts once per person that they opened the author's profile from a post, or followed
	// the author from it.
	MarkVisit(ctx context.Context, viewerID, threadID uint, followed bool) error
	Hide(viewerID, threadID uint) error
	Unhide(viewerID, threadID uint) error

	ExistsRepost(userID, originalThreadID uint) (bool, error)
	DeleteRepost(userID, originalThreadID uint) error
	Reactions(ctx context.Context, viewerID, threadID uint, kind, cursor string, limit int) (reactions []threadmodel.Reaction, next string, err error)
}
