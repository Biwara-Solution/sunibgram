package threadmodel

import (
	"time"

	"github.com/google/uuid"
)

type ListSort string

const (
	ListRecent ListSort = ""
	ListTop    ListSort = "top"
	ListLikes  ListSort = "likes"
)

// ListFilter says which posts a list shows. A zero field does not filter. Privacy, blocks and
// community access are always applied on top.
type ListFilter struct {
	AuthorID       uint
	NotAuthorID    uint
	ParentID       uint
	CommunityID    uint
	FacultyID      uint
	EventID        string
	EventOfficial  *bool
	Following      bool
	MyCommunities  bool
	AnyCommunity   bool
	CategoryID     *uuid.UUID
	LikedByViewer  bool
	SavedByViewer  bool
	CollectionID   uint
	HasMedia       bool
	Wanted         bool // without posts marked Not interested or seen three times
	SeenOften      bool // only posts seen three times, without those marked Not interested
	Types          []ThreadType
	Query          string
	Author         string // user name
	Days           int    // not older than this
	CommunityNames bool   // Query also matches the community name
	Sort           ListSort
}

// Page is one part of a list. Parents[i] is the post Threads[i] answers, or nil. ActionAt[i] is
// when the viewer liked or saved Threads[i], and is nil for other lists. Reasons is filled for
// For you only and may be shorter than Threads. An empty NextCursor means the list has ended.
type Page struct {
	Threads    []Thread
	Parents    []*Thread
	ActionAt   []time.Time
	Reasons    []FeedReason
	NextCursor string
}

// HiddenError says why the viewer may not open a post, so the app can tell them what to do. A block
// is never mentioned: that post is simply not found.
type HiddenError struct {
	// Reason is private, members or muted.
	Reason        string `json:"reason"`
	UserID        uint   `json:"user_id"`
	Username      string `json:"username"`
	CommunityID   uint   `json:"community_id,omitempty"`
	CommunityName string `json:"community_name,omitempty"`
}

func (e *HiddenError) Error() string { return "you cannot see this post" }

// ViewerFlags is what a viewer already did with a post and its author.
type ViewerFlags struct {
	Liked     bool
	Saved     bool
	Reposted  bool
	Pinned    bool
	Following bool
	// CannotReply: the author of the first post chose who can reply, and the viewer is not one of them.
	CannotReply bool
}
