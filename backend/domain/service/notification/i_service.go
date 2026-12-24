package notificationsvciface

import (
	"context"
	"time"

	notificationmodel "github.com/sunibgram/domain/model/notification"
)

type INotificationService interface {
	Send(kind string, senderID, referenceID uint, recipientIDs ...uint) error
	SendAboutEvent(kind, eventID string) error
	SendPostRemoved(reportID string) error
	SendEventReminders(ctx context.Context) error
	List(ctx context.Context, readerID uint, filter, cursor string, newSince time.Time, limit int) (notificationmodel.Page, error)
	CountNew(ctx context.Context, readerID uint) (int, error)
	MarkRead(ctx context.Context, readerID uint) error
	Delete(id, readerID uint) error
}
