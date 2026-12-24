package insightmodel

import "time"

// Periods are the numbers of days that the page offers.
var Periods = []int{7, 30, 90}

// Summary holds the numbers of one student for the last days, today included.
type Summary struct {
	HasPosts bool
	Views    int
	// ViewsBefore is nil when views were not counted yet for the whole period before.
	ViewsBefore *int
	// CountedSince is set when counting views began inside the period.
	CountedSince *time.Time
	Places       map[string]int
	MostViewed   []ViewedPost
	Repliers     int
	Likes        int
	Reposts      int
	NewFollowers int
}

type ViewedPost struct {
	ThreadID  uint
	Content   string
	CreatedAt time.Time
	Views     int
}

// Post holds the numbers of one post since it was made.
type Post struct {
	Views         int
	ProfileVisits int
	Follows       int
	// CountedSince is set when the post is older than counting.
	CountedSince *time.Time
}
