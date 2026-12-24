package insightdto

import (
	"time"

	insightmodel "github.com/sunibgram/domain/model/insight"
	dtoutils "github.com/sunibgram/webapi/dto/_shared"
)

type SummaryResponse struct {
	HasPosts     bool                    `json:"has_posts"`
	Views        int                     `json:"views"`
	ViewsBefore  *int                    `json:"views_before"`
	CountedSince *dtoutils.FormattedTime `json:"counted_since"`
	Places       map[string]int          `json:"places"`
	MostViewed   []ViewedPost            `json:"most_viewed"`
	Repliers     int                     `json:"repliers"`
	Likes        int                     `json:"likes"`
	Reposts      int                     `json:"reposts"`
	NewFollowers int                     `json:"new_followers"`
}

type ViewedPost struct {
	ID        uint                   `json:"id"`
	Content   string                 `json:"content"`
	CreatedAt dtoutils.FormattedTime `json:"created_at"`
	Views     int                    `json:"views"`
}

type PostResponse struct {
	Views         int                     `json:"views"`
	ProfileVisits int                     `json:"profile_visits"`
	Follows       int                     `json:"follows"`
	CountedSince  *dtoutils.FormattedTime `json:"counted_since"`
}

func ToSummary(s *insightmodel.Summary) SummaryResponse {
	most := make([]ViewedPost, len(s.MostViewed))
	for i, p := range s.MostViewed {
		most[i] = ViewedPost{ID: p.ThreadID, Content: p.Content, CreatedAt: dtoutils.Wrap(p.CreatedAt), Views: p.Views}
	}
	return SummaryResponse{
		HasPosts: s.HasPosts, Views: s.Views, ViewsBefore: s.ViewsBefore, CountedSince: timeOrNil(s.CountedSince), Places: s.Places,
		MostViewed: most, Repliers: s.Repliers, Likes: s.Likes, Reposts: s.Reposts, NewFollowers: s.NewFollowers,
	}
}

func ToPost(p *insightmodel.Post) PostResponse {
	return PostResponse{Views: p.Views, ProfileVisits: p.ProfileVisits, Follows: p.Follows, CountedSince: timeOrNil(p.CountedSince)}
}

func timeOrNil(t *time.Time) *dtoutils.FormattedTime {
	if t == nil {
		return nil
	}
	f := dtoutils.Wrap(*t)
	return &f
}
