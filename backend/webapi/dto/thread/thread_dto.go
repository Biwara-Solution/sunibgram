package threaddto

import (
	threadmodel "github.com/sunibgram/domain/model/thread"
	utils "github.com/sunibgram/webapi/dto/_shared"
	threadmediadto "github.com/sunibgram/webapi/dto/thread_media"

	threadpolldto "github.com/sunibgram/webapi/dto/thread_poll"
)

type MentionUserResponse struct {
	UserID      string `json:"user_id"`
	Username    string `json:"username"`
	Name        string `json:"name"`
	UserProfile string `json:"user_profile"`
	IsFollowing bool   `json:"is_following"`
}

type CreateThreadRequest struct {
	Content         string  `json:"content"`
	ParentID        *uint   `json:"parent_id"`
	EventID         *string `json:"event_id"`
	ReplyPermission *string `json:"reply_permission"`
}

type UpdateThreadRequest struct {
	Content string  `json:"content"`
	EventID *string `json:"event_id"`
}

type UpdateReplyPermissionRequest struct {
	ReplyPermission string `json:"reply_permission"`
}

type ThreadResponse struct {
	ThreadID        uint                                 `json:"thread_id"`
	UserID          uint                                 `json:"user_id"`
	Username        string                               `json:"username"`
	Content         string                               `json:"content"`
	ReplyPermission string                               `json:"reply_permission"`
	ParentID        *uint                                `json:"parent_id,omitempty"`
	RootID          *uint                                `json:"root_id,omitempty"`
	EventID         *string                              `json:"event_id,omitempty"`
	EventName       *string                              `json:"event_name,omitempty"`
	Media           []threadmediadto.ThreadMediaResponse `json:"media"`
	Poll            *threadpolldto.PollResponse          `json:"poll,omitempty"`
	LikeCount       int                                  `json:"like_count"`
	RepostCount     int                                  `json:"repost_count"`
	BookmarkCount   int                                  `json:"bookmark_count"`
	CommentCount    int                                  `json:"comment_count"`
	RepostedAt      *utils.FormattedTime                 `json:"reposted_at,omitempty"`
	CreatedAt       utils.FormattedTime                  `json:"created_at"`
	UpdatedAt       utils.FormattedTime                  `json:"updated_at"`
}

type PaginatedThreadsResponse struct {
	Data  []ThreadResponse `json:"data"`
	Total int64            `json:"total"`
	Page  int              `json:"page"`
	Limit int              `json:"limit"`
}

type ReplyResponse struct {
	Parent *ThreadResponse `json:"parent,omitempty"`
	Reply  ThreadResponse  `json:"reply"`
}

type FeedAuthorFaculty struct {
	FacultyID   uint   `json:"faculty_id"`
	FacultyName string `json:"faculty_name"`
}

type FeedAuthor struct {
	ID        uint               `json:"id"`
	Name      string             `json:"name"`
	Username  string             `json:"username"`
	AvatarURL string             `json:"avatar_url,omitempty"`
	Faculty   *FeedAuthorFaculty `json:"faculty,omitempty"`
}

type FeedStats struct {
	Likes     int `json:"likes"`
	Reposts   int `json:"reposts"`
	Bookmarks int `json:"bookmarks"`
	Comments  int `json:"comments"`
	Shares    int `json:"shares"`
}

type FeedParentContext struct {
	ID              uint                                 `json:"id"`
	ParentID        *uint                                `json:"parent_id,omitempty"`
	RootID          *uint                                `json:"root_id,omitempty"`
	EventID         *string                              `json:"event_id,omitempty"`
	EventName       *string                              `json:"event_name,omitempty"`
	Community       *FeedCommunity                       `json:"community,omitempty"`
	Author          FeedAuthor                           `json:"author"`
	Content         string                               `json:"content"`
	ReplyPermission string                               `json:"reply_permission"`
	Media           []threadmediadto.ThreadMediaResponse `json:"media"`
	Poll            *threadpolldto.PollResponse          `json:"poll,omitempty"`
	Stats           FeedStats                            `json:"stats"`
	CreatedAt       utils.FormattedTime                  `json:"created_at"`
	UpdatedAt       utils.FormattedTime                  `json:"updated_at"`
	Quote           *FeedQuote                           `json:"quote,omitempty"`
}

// FeedQuote is the post shown under the words of a quote. Without Post it cannot be shown.
type FeedQuote struct {
	ID      uint               `json:"id"`
	Deleted bool               `json:"deleted,omitempty"`
	Post    *FeedParentContext `json:"post,omitempty"`
}

type FeedCommunity struct {
	ID   uint   `json:"id"`
	Name string `json:"name"`
}

type FeedItemResponse struct {
	Type               string                               `json:"type"`
	ParentContext      *FeedParentContext                   `json:"parent_context,omitempty"`
	ID                 uint                                 `json:"id"`
	ParentID           *uint                                `json:"parent_id,omitempty"`
	RootID             *uint                                `json:"root_id,omitempty"`
	EventID            *string                              `json:"event_id,omitempty"`
	EventName          *string                              `json:"event_name,omitempty"`
	Community          *FeedCommunity                       `json:"community,omitempty"`
	Content            string                               `json:"content"`
	ReplyPermission    string                               `json:"reply_permission"`
	CreatedAt          utils.FormattedTime                  `json:"created_at"`
	UpdatedAt          utils.FormattedTime                  `json:"updated_at"`
	TimeAgo            string                               `json:"time_ago"`
	ActionAt           *utils.FormattedTime                 `json:"action_at,omitempty"`
	Reason             *threadmodel.FeedReason              `json:"reason,omitempty"`
	RepostedAt         *utils.FormattedTime                 `json:"reposted_at,omitempty"`
	RepostedByID       *uint                                `json:"reposted_by_id,omitempty"`
	RepostedByUsername string                               `json:"reposted_by_username,omitempty"`
	RepostedByName     string                               `json:"reposted_by_name,omitempty"`
	OriginalThreadID   *uint                                `json:"original_thread_id,omitempty"`
	Author             FeedAuthor                           `json:"author"`
	Stats              FeedStats                            `json:"stats"`
	Media              []threadmediadto.ThreadMediaResponse `json:"media"`
	Poll               *threadpolldto.PollResponse          `json:"poll,omitempty"`
	Quote              *FeedQuote                           `json:"quote,omitempty"`
	IsLiked            bool                                 `json:"is_liked"`
	IsBookmarked       bool                                 `json:"is_bookmarked"`
	IsReposted         bool                                 `json:"is_reposted"`
	IsPinned           bool                                 `json:"is_pin,omitempty"`
	IsFollowing        bool                                 `json:"is_following"`
	CannotReply        bool                                 `json:"cannot_reply,omitempty"`
	// EndsAt is set while a 24-hour post is up. Its Stats are 0 for everyone but the author.
	EndsAt *utils.FormattedTime `json:"ends_at,omitempty"`
	// ArchiveRule is only set in the archive: author, age or day (a 24-hour post).
	ArchiveRule        *string `json:"archive_rule,omitempty"`
	PinnedByAdmin      *bool   `json:"pinned_by_admin,omitempty"`
	PinnedByEventAdmin *bool   `json:"pinned_by_event_admin,omitempty"`
}

// SeenRequest lists posts that were on screen and for how long.
type SeenRequest struct {
	Posts []threadmodel.SeenPost `json:"posts"`
}

type ArchiveAfterRequest struct {
	Days int `json:"days"`
}

// FeedMeta describes one page of a list with page numbers.
type FeedMeta struct {
	Total int64 `json:"total"`
	Page  int   `json:"page"`
	Limit int   `json:"limit"`
}

// PostListMeta says how a list of posts continues. NextCursor is missing on the last page.
type PostListMeta struct {
	NextCursor string `json:"next_cursor,omitempty"`
	// LastID is the newest post when the first For you page was made. The app asks
	// /threads/feed/new-count what came after it.
	LastID uint `json:"last_id,omitempty"`
}

type PaginatedFeedResponse struct {
	Data []FeedItemResponse `json:"data"`
	Meta PostListMeta       `json:"meta"`
}

type MediaOnlyItem struct {
	ThreadID uint                                 `json:"thread_id"`
	Media    []threadmediadto.ThreadMediaResponse `json:"media"`
}

type PaginatedMediaOnlyResponse struct {
	Data []MediaOnlyItem `json:"data"`
	Meta PostListMeta    `json:"meta"`
}
