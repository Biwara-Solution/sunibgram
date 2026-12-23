package threadmodel

type ReasonKind string

const (
	ReasonReplies   ReasonKind = "replies" // the viewer often answers this person
	ReasonCommunity ReasonKind = "community"
	ReasonFollowing ReasonKind = "following"
	ReasonFriends   ReasonKind = "friends" // Count people the viewer follows liked it
	ReasonFaculty   ReasonKind = "faculty"
	ReasonPopular   ReasonKind = "popular"
	ReasonNew       ReasonKind = "new"
)

// FeedReason says why a post is in For you. It is empty for the older posts after the ranked ones.
type FeedReason struct {
	Kind  ReasonKind `json:"kind"`
	Count int        `json:"count,omitempty"`
}

// SeenPost is a post that was on screen. Under a second counts as scrolled past.
type SeenPost struct {
	ID      uint `json:"id"`
	Seconds int  `json:"seconds"`
}
