package notificationmodel

import (
	"errors"
	"time"
)

// The reference is a post, a community or a community event. For follows it is the followed person.
const (
	TypeLike              = "like"
	TypeRepost            = "repost"
	TypeReply             = "comment"
	TypeMention           = "mention"
	TypeFollow            = "follow"
	TypeFollowRequest     = "follow_request"
	TypeFollowAccepted    = "follow_accepted"
	TypeCommunityRequest  = "community_request"
	TypeCommunityAccepted = "community_accepted"
	TypeEventInvite       = "community_event_invite"
	TypeEventMention      = "community_event_mention"
)

type Notification struct {
	ID              uint
	Type            string
	SenderUserID    uint
	RecipientUserID uint
	ReferenceID     uint
	CreatedAt       time.Time
}

// Item is one row of Activity as its reader sees it. The actor is the newest person who did it.
type Item struct {
	ID           uint
	Type         string
	ReferenceID  uint
	CreatedAt    time.Time
	IsNew        bool
	ActorID      uint
	ActorName    string
	ActorAvatar  string
	ActorPrivate bool
	IsFollowing  bool   // the reader follows the actor
	Others       int    // more people who liked or reposted the same post
	Text         string // of the post
	HasMedia     bool
	Title        string // of the community or the event
}

type Page struct {
	Items      []Item
	NextCursor string
	// NewSince is when the reader last read Activity. The app sends it back for the rest of the
	// visit, because opening Activity marks it read and the rows must keep their mark.
	NewSince time.Time
}

// ParseFilter returns the types a filter of Activity shows. No types means all of them.
func ParseFilter(name string) ([]string, error) {
	switch name {
	case "":
		return nil, nil
	case "follows":
		return []string{TypeFollow, TypeFollowRequest, TypeFollowAccepted}, nil
	case "replies":
		return []string{TypeReply}, nil
	case "mentions":
		return []string{TypeMention, TypeEventMention}, nil
	case "reposts":
		return []string{TypeRepost}, nil
	case "communities":
		return []string{TypeCommunityRequest, TypeCommunityAccepted, TypeEventInvite}, nil
	}
	return nil, errors.New("unknown filter")
}
