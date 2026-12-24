package threadsvciface

import (
	"context"

	exploremodel "github.com/sunibgram/domain/model/explore"
	threadmodel "github.com/sunibgram/domain/model/thread"
	threadmediamodel "github.com/sunibgram/domain/model/thread_media"
	threadpollmodel "github.com/sunibgram/domain/model/thread_poll"
)

// NewPost is what somebody wants to post. Media and Poll are stored already: drop them when Create fails.
type NewPost struct {
	Content string
	// CommunityID is empty for a reply, also in a community: the reply follows its parent.
	CommunityID       *uint
	ParentID, QuoteID *uint
	EventID           *string
	ReplyPermission   string
	ForADay           bool
	Media             []threadmediamodel.ThreadMedia
	Poll              *threadpollmodel.ThreadPoll
}

type IThreadService interface {
	Create(ctx context.Context, userID uint, post NewPost) (*threadmodel.Thread, error)
	UpdateReplyPermission(ctx context.Context, threadID, userID uint, replyPermission string) error
	GetByID(viewerID, id uint) (*threadmodel.Thread, error)
	Update(ctx context.Context, id, userID uint, content string) (*threadmodel.Thread, error)
	Delete(ctx context.Context, id, userID uint) error
	Archive(id, userID uint) error
	Restore(id, userID uint) error
	Archived(ctx context.Context, userID uint, query, cursor string, limit int) (*threadmodel.Page, error)
	CountOld(ctx context.Context, userID uint, days int) (int64, error)
	// ArchiveAfter archives the user's posts by themselves from this age, beginning now. 0 turns it off.
	ArchiveAfter(ctx context.Context, userID uint, days int) error
	RemoveFromCommunity(ctx context.Context, communityID, adminID, threadID uint) error
	Repost(ctx context.Context, userID, threadID uint) error
	Unrepost(ctx context.Context, userID, threadID uint) error
	CanViewUserThreads(ctx context.Context, requesterID, targetUserID uint) error
	GetMentionUsers(ctx context.Context, userID uint, query string, limit int) ([]exploremodel.ExploreUserResult, error)
	List(ctx context.Context, viewerID uint, filter threadmodel.ListFilter, cursor string, limit int) (*threadmodel.Page, error)
	ForYou(ctx context.Context, viewerID uint, cursor string, limit int) (*threadmodel.Page, error)
	GetChain(ctx context.Context, viewerID, threadID uint, sort threadmodel.ListSort, cursor string, limit int) (*threadmodel.Page, error)
	// Reactions lists who liked or reposted a post, with the number of its quotes on the first page.
	Reactions(ctx context.Context, viewerID, threadID uint, kind, cursor string, limit int) (reactions []threadmodel.Reaction, next string, quotes int64, err error)
	Quotes(ctx context.Context, viewerID, threadID uint, cursor string, limit int) (*threadmodel.Page, error)
	// Quoted loads the posts that a page of quotes points at. A post the viewer may not see is nil,
	// and one that was deleted is missing.
	Quoted(viewerID uint, ids []uint) (map[uint]*threadmodel.Thread, error)
	ViewerFlags(ctx context.Context, viewerID uint, threadIDs []uint) (map[uint]threadmodel.ViewerFlags, error)
	CountNew(ctx context.Context, viewerID, sinceID uint) (int64, error)
	LastID(ctx context.Context) (uint, error)
	MarkSeen(ctx context.Context, viewerID uint, seen []threadmodel.SeenPost) error
	// MarkVisit counts once per person that they opened the author's profile from a post, or followed
	// the author from it.
	MarkVisit(ctx context.Context, viewerID, threadID uint, followed bool) error
	// Hide marks a post Not interested: it leaves For you, and posts like it count less.
	Hide(viewerID, threadID uint) error
	Unhide(viewerID, threadID uint) error
}
