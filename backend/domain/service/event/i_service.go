package eventsvciface

import (
	"context"
	"mime/multipart"
	"time"

	eventreviewmodel "github.com/sunibgram/domain/model/event_review"
	facultylocationmodel "github.com/sunibgram/domain/model/faculty_location"
	threadmodel "github.com/sunibgram/domain/model/thread"
)

type EventInput struct {
	Title       string
	Description string
	Location    string
	Type        string
	StartTime   time.Time
	EndTime     time.Time
	CampusIDs   []uint // no campus keeps the campuses of an event that is changed
	Banner      *multipart.FileHeader
	ClearBanner bool
	Document    *multipart.FileHeader
}

type IEventService interface {
	Create(ctx context.Context, userID uint, input EventInput) (*threadmodel.Event, error)
	Update(ctx context.Context, id string, userID uint, input EventInput) (*threadmodel.Event, error)
	// Delete by the organiser cancels an event that people joined. They keep it in their list and
	// get a notice. Every other event is really deleted.
	Delete(ctx context.Context, id string, userID uint, isAdmin bool) error
	Get(ctx context.Context, id string, viewerID uint, isAdmin bool) (*threadmodel.EventItem, error)
	List(ctx context.Context, viewerID uint, filter threadmodel.EventFilter, page, limit int) ([]threadmodel.EventItem, error)
	GetThreads(ctx context.Context, viewerID uint, id, sort, cursor string, limit int) (*threadmodel.Page, error)
	// GetAudienceByEventIDs returns each event's target campuses, keyed by event id.
	GetAudienceByEventIDs(eventIDs []string) (map[string][]facultylocationmodel.FacultyLocation, error)

	// For admins of the app.
	GetAdminEvents(status, name string, page, limit int) ([]threadmodel.Event, int64, error)
	GetReviews(eventID string) ([]eventreviewmodel.EventReview, error)
	// Approve needs the version the admin read, so a later change is not approved unseen.
	Approve(id string, adminID uint, version int64) error
	Decline(id string, adminID uint, reason string) error
	RequestRevision(id string, adminID uint, note string) error

	GetURL(objectName string) string
	GeneratePresignedAttachmentURL(ctx context.Context, objectName string) (string, error)
}
