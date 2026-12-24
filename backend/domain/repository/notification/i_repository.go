package notificationrepoiface

import (
	"context"
	"time"

	notificationmodel "github.com/sunibgram/domain/model/notification"
)

type INotificationRepository interface {
	// Save writes one notice for each person who wants it, and returns those people. People who
	// muted the sender, a block either way and people who turned off likes are left out.
	Save(kind string, senderID, referenceID uint, recipientIDs []uint) ([]uint, error)
	// SaveAboutEvent tells the people who joined that an event is cancelled, or the organiser what
	// an admin answered.
	SaveAboutEvent(kind, eventID string) ([]uint, error)
	// SavePostRemoved tells the author of the reported post.
	SavePostRemoved(reportID string) ([]uint, error)
	// SaveEventReminders tells everyone who joined an event more than a day ahead that it starts
	// within a day. Nobody gets it twice for the same start time.
	SaveEventReminders(ctx context.Context) ([]uint, error)
	// List is newest first. What is gone or undone (a deleted post, an unlike, an answered request)
	// is not in it. A zero newSince means since the reader last read Activity.
	List(ctx context.Context, readerID uint, types []string, cursor string, newSince time.Time, limit int) (notificationmodel.Page, error)
	// CountNew counts up to 100.
	CountNew(ctx context.Context, readerID uint) (int, error)
	MarkRead(ctx context.Context, readerID uint) error
	Delete(id, readerID uint) error
}
