package eventrepoiface

import (
	"context"

	facultylocationmodel "github.com/sunibgram/domain/model/faculty_location"
	threadmodel "github.com/sunibgram/domain/model/thread"
)

type IEventRepository interface {
	Save(event *threadmodel.Event, campusIDs []uint) error
	FindByID(id string) (*threadmodel.Event, error)
	// Find returns the event as the viewer sees it. An event the viewer may not open is not found:
	// one that is not approved, a cancelled one they never joined, or a block between them and the
	// organiser. Admins of the app see every event.
	Find(ctx context.Context, id string, viewerID uint, isAdmin bool) (*threadmodel.EventItem, error)
	// List orders past events from the newest and all others by when they start.
	List(ctx context.Context, viewerID uint, filter threadmodel.EventFilter, page, limit int) ([]threadmodel.EventItem, error)
	// FindAudienceByEventIDs returns each event's target campuses, keyed by event id.
	FindAudienceByEventIDs(eventIDs []string) (map[string][]facultylocationmodel.FacultyLocation, error)
	// FindAdmin has the waiting events first, from the oldest. The name is a part of the title or of
	// the username of the organiser.
	FindAdmin(status, name string, page, limit int) ([]threadmodel.Event, int64, error)
	// Update keeps the campuses when campusIDs is empty.
	// Update changes nothing when the status is not from any more.
	Update(event *threadmodel.Event, from string, campusIDs []uint) error
	Cancel(id string) error
	// Review saves the answer of an admin and the state it leads to. It returns false when the
	// event was not in one of the states in from any more.
	Review(id string, adminID uint, status, note string, from ...string) (bool, error)
	Delete(id string) error
	IsThreadInEvent(eventID string, threadID uint) (bool, error)
}
