package eventdto

import (
	"errors"
	"strings"
	"time"

	utils "github.com/sunibgram/webapi/dto/_shared"
	eventreviewdto "github.com/sunibgram/webapi/dto/event_review"
	threaddto "github.com/sunibgram/webapi/dto/thread"
)

// EventTime is written and read as the clock shows it on campus, without a time zone.
type EventTime struct {
	time.Time
}

// Every campus follows the time of Jakarta, which has no summer time.
var campusTime = time.FixedZone("WIB", 7*60*60)

func (et EventTime) MarshalJSON() ([]byte, error) {
	if et.Time.IsZero() {
		return []byte("null"), nil
	}
	return []byte(`"` + et.Time.In(campusTime).Format(time.DateTime) + `"`), nil
}

// ParseEventTime returns a zero time for an empty text.
func ParseEventTime(text string) (time.Time, error) {
	text = strings.TrimSpace(text)
	if text == "" {
		return time.Time{}, nil
	}
	for _, layout := range []string{time.DateTime, "2006-01-02 15:04", "2006-01-02T15:04", time.RFC3339Nano} {
		if t, err := time.ParseInLocation(layout, text, campusTime); err == nil {
			return t, nil
		}
	}
	return time.Time{}, errors.New("invalid event time")
}

// FacultyLocationMini is a campus summary in an event's region audience.
type FacultyLocationMini struct {
	ID           uint   `json:"id"`
	Name         string `json:"name"`
	Region       string `json:"region"`
	IsAllRegions bool   `json:"is_all_regions"`
}

type OrganiserResponse struct {
	UserID   uint   `json:"user_id"`
	Username string `json:"username"`
}

type EventDocResponse struct {
	Name string `json:"name"`
	URL  string `json:"url"`
}

// EventResponse is an event in a list. It has no documents and no history.
type EventResponse struct {
	ID          string                `json:"id"`
	UserID      uint                  `json:"user_id"`
	Title       string                `json:"title"`
	Description string                `json:"description"`
	Location    string                `json:"location"`
	Type        string                `json:"type"`
	Status      string                `json:"status"`
	StartTime   EventTime             `json:"start_time"`
	EndTime     EventTime             `json:"end_time"`
	BannerURL   string                `json:"banner_url,omitempty"`
	Audience    []FacultyLocationMini `json:"audience"`
	Organiser   *OrganiserResponse    `json:"organiser,omitempty"`
	IsJoined    bool                  `json:"is_joined"`
	GoingCount  *int                  `json:"going_count,omitempty"` // only for the organiser
	CreatedAt   utils.FormattedTime   `json:"created_at"`
	UpdatedAt   utils.FormattedTime   `json:"updated_at"`
	// Version changes with every edit. An admin sends back the one they read.
	Version int64 `json:"version"`
}

type EventDetailResponse struct {
	EventResponse
	Docs       []EventDocResponse                            `json:"docs"`
	ReviewNote string                                        `json:"review_note,omitempty"` // only for the organiser
	Notes      []eventreviewdto.EventAdminReviewNoteResponse `json:"notes,omitempty"`       // only for admins
}

type PaginatedEventsForAdmin struct {
	Data []EventResponse    `json:"data"`
	Meta threaddto.FeedMeta `json:"meta"`
}

type EventMiniResponse struct {
	ID        string `json:"id"`
	Title     string `json:"title"`
	BannerURL string `json:"banner_url,omitempty"`
}
