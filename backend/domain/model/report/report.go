package reportmodel

import (
	"time"

	"github.com/google/uuid"
	"gorm.io/gorm"

	threadmodel "github.com/sunibgram/domain/model/thread"
)

const (
	ReportStatusPending  = "pending"
	ReportStatusResolved = "resolved"
	ReportStatusRejected = "rejected"
)

func IsValidStatus(status string) bool {
	return status == ReportStatusPending || status == ReportStatusResolved || status == ReportStatusRejected
}

const (
	AboutPerson = "person"
	AboutPost   = "post"
	AboutReply  = "reply"
)

type Report struct {
	ID         uuid.UUID `gorm:"type:uuid;primaryKey"`
	ReporterID uint      `gorm:"not null"`
	About      string    `gorm:"not null"`
	// The reported account, or the author of the reported post.
	ReportedUserID *uint
	ReportedPostID *uint     // empty again when the post is deleted
	PostText       string    // what the post said when it was reported
	ViolationID    uuid.UUID `gorm:"type:uuid;not null"`
	Explanation    string    `gorm:"not null"`
	Status         string    `gorm:"not null"`
	ClosedBy       *uint
	ClosedAt       *time.Time
	CreatedAt      time.Time
	UpdatedAt      time.Time
}

func (r *Report) BeforeCreate(tx *gorm.DB) error {
	if r.ID == uuid.Nil {
		r.ID = uuid.New()
	}
	return nil
}

// Item is a report as an admin reads it, with the names in place of the ids.
type Item struct {
	Report
	ViolationName string
	PersonName    string
	PersonAvatar  string
	HasMedia      bool
	ReporterName  string
	ClosedByName  string
}

// Detail adds what an admin needs to decide. Post is nil for a report about a person and for a
// post that is gone.
type Detail struct {
	Item
	Post         *threadmodel.Thread
	Parent       *threadmodel.Thread
	OtherReports int // more reports about the same person, open or closed
	SamePost     int // more open reports about the same post
}
