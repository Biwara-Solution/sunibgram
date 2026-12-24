package threadmodel

import (
	"database/sql/driver"
	"encoding/json"
	"errors"
	"io"
	"path/filepath"
	"strings"
	"time"
	"unicode/utf8"

	"github.com/google/uuid"
	"gorm.io/gorm"

	usermodel "github.com/sunibgram/domain/model/user"
)

const (
	EventOfficial   = "official"
	EventUnofficial = "unofficial"

	EventPending   = "pending"
	EventRevision  = "revision" // an admin asked for changes
	EventApproved  = "approved"
	EventDeclined  = "declined"
	EventCancelled = "cancelled" // stays for the people who joined
)

type Event struct {
	ID               string    `gorm:"type:varchar(36);primaryKey;column:id"`
	UserID           uint      `gorm:"not null"`
	Title            string    `gorm:"type:varchar(255);not null"`
	Description      string    `gorm:"type:text"`
	Location         string    `gorm:"type:varchar(255)"`
	Type             string    `gorm:"type:varchar(20);not null;default:'unofficial'"`
	Status           string    `gorm:"type:varchar(20);not null;default:'pending'"`
	StartTime        time.Time `gorm:"not null"`
	EndTime          time.Time `gorm:"not null"`
	BannerObjectName string    `gorm:"type:varchar(500)"`
	Docs             EventDocs `gorm:"type:jsonb;default:'[]';column:docs"`
	ParticipantCount int       `gorm:"not null;default:0"`
	CreatedAt        time.Time
	UpdatedAt        time.Time
	User             usermodel.User `gorm:"foreignKey:UserID;references:UserID"`
}

func (e *Event) BeforeCreate(tx *gorm.DB) error {
	if e.ID == "" {
		e.ID = uuid.NewString()
	}
	return nil
}

func (e *Event) IsOver() bool {
	return e.EndTime.Before(time.Now())
}

func (e *Event) CanEdit() bool {
	return !e.IsOver() && (e.Status == EventPending || e.Status == EventRevision || e.Status == EventApproved)
}

// Check cleans the texts and says what is wrong with an event before it is saved.
func (e *Event) Check() error {
	e.Title, e.Description, e.Location = strings.TrimSpace(e.Title), strings.TrimSpace(e.Description), strings.TrimSpace(e.Location)
	switch {
	case e.Title == "":
		return errors.New("title is required")
	case utf8.RuneCountInString(e.Title) > 255:
		return errors.New("title must be 255 characters or less")
	case utf8.RuneCountInString(e.Description) > 2000:
		return errors.New("description must be 2000 characters or less")
	case utf8.RuneCountInString(e.Location) > 255:
		return errors.New("location must be 255 characters or less")
	case e.Type != EventOfficial && e.Type != EventUnofficial:
		return errors.New("type must be official or unofficial")
	case e.StartTime.IsZero():
		return errors.New("start_time is required")
	case e.EndTime.IsZero():
		return errors.New("end_time is required")
	case !e.EndTime.After(e.StartTime):
		return errors.New("end_time must be after start_time")
	case e.IsOver():
		return errors.New("event has already ended")
	}
	return nil
}

// EventItem is an event as one person sees it.
type EventItem struct {
	Event
	OrganiserName string
	IsJoined      bool
	ReviewNote    string // only for the organiser: what an admin wrote last
}

// EventFilter picks a list of events. Without Mine or Joined it holds approved events only.
type EventFilter struct {
	When     string // EventsUpcoming, EventsNow, EventsPast, or everything
	Query    string
	CampusID uint
	Mine     bool // events the viewer organises, in any state
	Joined   bool // events the viewer goes to, cancelled ones too
}

const (
	EventsUpcoming = "upcoming"
	EventsNow      = "now"
	EventsPast     = "past"
)

func (f EventFilter) Validate() error {
	switch f.When {
	case "", EventsUpcoming, EventsNow, EventsPast:
		return nil
	}
	return errors.New("invalid time: use upcoming, now or past")
}

type EventDoc struct {
	ObjectName string `json:"object_name"`
	Name       string `json:"name,omitempty"`
}

type EventDocs []EventDoc

func (p EventDocs) Value() (driver.Value, error) {
	if len(p) == 0 {
		return "[]", nil
	}
	b, err := json.Marshal(p)
	if err != nil {
		return nil, err
	}
	return string(b), nil
}

func (p *EventDocs) Scan(value any) error {
	if value == nil {
		*p = EventDocs{}
		return nil
	}

	switch v := value.(type) {
	case []byte:
		return json.Unmarshal(v, p)
	case string:
		return json.Unmarshal([]byte(v), p)
	default:
		return errors.New("invalid event docs value")
	}
}

// eventDocStarts are the first bytes of each kind of document.
var eventDocStarts = map[string]string{".pdf": "%PDF-", ".docx": "PK\x03\x04", ".doc": "\xD0\xCF\x11\xE0"}

func ValidateEventDocExt(filename string) error {
	if eventDocStarts[strings.ToLower(filepath.Ext(filename))] == "" {
		return errors.New("document must be a .pdf, .doc or .docx file")
	}
	return nil
}

// ValidateEventDocFile checks that the file is what its name says, and goes back to its start.
func ValidateEventDocFile(filename string, file io.ReadSeeker) error {
	want := eventDocStarts[strings.ToLower(filepath.Ext(filename))]
	start := make([]byte, len(want))
	if _, err := io.ReadFull(file, start); err != nil || want == "" || string(start) != want {
		return errors.New("document must be a .pdf, .doc or .docx file")
	}
	_, err := file.Seek(0, io.SeekStart)
	return err
}

type ThreadEvent struct {
	ThreadID  uint      `gorm:"primaryKey;column:thread_id"`
	EventID   string    `gorm:"type:varchar(36);primaryKey;column:event_id"`
	CreatedAt time.Time `gorm:"type:timestamptz"`
	Thread    Thread    `gorm:"foreignKey:ThreadID;references:ThreadID;constraint:OnDelete:CASCADE"`
	Event     Event     `gorm:"foreignKey:EventID;references:ID;constraint:OnDelete:CASCADE"`
}
