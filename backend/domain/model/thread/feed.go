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

// SeenPost is a post that was on screen. In a feed, under a second counts as scrolled past.
type SeenPost struct {
	ID      uint      `json:"id"`
	Seconds int       `json:"seconds"`
	From    ViewPlace `json:"from"`
}

// ViewPlace is where a post was seen.
type ViewPlace string

const (
	PlaceForYou    ViewPlace = "for_you"
	PlaceFollowing ViewPlace = "following"
	PlaceFaculty   ViewPlace = "faculty"
	PlaceProfile   ViewPlace = "profile"
	PlaceSearch    ViewPlace = "search"
	PlaceOther     ViewPlace = "other"
)

// Clean corrects what the app sent. Passing a post outside the feeds says nothing about its topic:
// the reader was looking for something else.
func (s *SeenPost) Clean() {
	s.Seconds = min(max(s.Seconds, 0), 600)
	switch s.From {
	case PlaceForYou, PlaceFollowing, PlaceFaculty:
		return
	case PlaceProfile, PlaceSearch:
	default:
		s.From = PlaceOther
	}
	s.Seconds = max(s.Seconds, 1)
}
