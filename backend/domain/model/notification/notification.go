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
	TypeQuote             = "quote" // the reference is the new post
	TypeFollow            = "follow"
	TypeFollowRequest     = "follow_request"
	TypeFollowAccepted    = "follow_accepted"
	TypeCommunityRequest  = "community_request"
	TypeCommunityAccepted = "community_accepted"
	TypeEventInvite       = "community_event_invite"
	TypeEventMention      = "community_event_mention"

	// About a campus event, whose id is EventID. The sender is always the organiser.
	TypeEventReminder  = "event_reminder"
	TypeEventCancelled = "event_cancelled"
	TypeEventApproved  = "event_approved"
	TypeEventRevision  = "event_revision"
	TypeEventDeclined  = "event_declined"

	// An admin of the app removed a reported post. The text and the reason come from the report, and
	// the sender is the author, because nobody is told which admin it was.
	TypePostRemoved = "post_removed"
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
	Title        string // of the community or the event, or why a post was removed
	EventID      string
	EventStart   time.Time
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
	case "quotes":
		return []string{TypeQuote}, nil
	case "reposts":
		return []string{TypeRepost}, nil
	case "communities":
		return []string{TypeCommunityRequest, TypeCommunityAccepted, TypeEventInvite,
			TypeEventReminder, TypeEventCancelled, TypeEventApproved, TypeEventRevision, TypeEventDeclined}, nil
	}
	return nil, errors.New("unknown filter")
}
