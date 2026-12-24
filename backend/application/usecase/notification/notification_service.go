package notificationuc

import (
	"context"
	"time"

	"github.com/sunibgram/application/helper"
	storageuc "github.com/sunibgram/application/usecase/storage"
	notificationmodel "github.com/sunibgram/domain/model/notification"
	notificationrepoiface "github.com/sunibgram/domain/repository/notification"
	notificationsvciface "github.com/sunibgram/domain/service/notification"
	sockethubsvciface "github.com/sunibgram/domain/service/socket_hub"
)

type NotificationService struct {
	notificationRepo notificationrepoiface.INotificationRepository
	storageUsecase   *storageuc.StorageUsecase
	hub              sockethubsvciface.IHub
}

func NewNotificationService(
	notificationRepo notificationrepoiface.INotificationRepository,
	storageUsecase *storageuc.StorageUsecase,
	hub sockethubsvciface.IHub,
) notificationsvciface.INotificationService {
	return &NotificationService{notificationRepo: notificationRepo, storageUsecase: storageUsecase, hub: hub}
}

// Send tells the open apps only that something is new. They ask for the list when it is on screen,
// so many likes at once do not send the same row again and again.
func (s *NotificationService) Send(kind string, senderID, referenceID uint, recipientIDs ...uint) error {
	notified, err := s.notificationRepo.Save(kind, senderID, referenceID, recipientIDs)
	if err != nil || len(notified) == 0 {
		return err
	}
	s.hub.Send(notified, "notification:new", map[string]any{"type": kind, "actor_id": senderID})
	return nil
}

func (s *NotificationService) SendAboutEvent(kind, eventID string) error {
	notified, err := s.notificationRepo.SaveAboutEvent(kind, eventID)
	s.tell(notified, kind)
	return err
}

func (s *NotificationService) SendPostRemoved(reportID string) error {
	notified, err := s.notificationRepo.SavePostRemoved(reportID)
	s.tell(notified, notificationmodel.TypePostRemoved)
	return err
}

func (s *NotificationService) SendEventReminders(ctx context.Context) error {
	notified, err := s.notificationRepo.SaveEventReminders(ctx)
	s.tell(notified, notificationmodel.TypeEventReminder)
	return err
}

func (s *NotificationService) tell(userIDs []uint, kind string) {
	if len(userIDs) > 0 {
		s.hub.Send(userIDs, "notification:new", map[string]any{"type": kind})
	}
}

func (s *NotificationService) List(ctx context.Context, readerID uint, filter, cursor string, newSince time.Time, limit int) (notificationmodel.Page, error) {
	types, err := notificationmodel.ParseFilter(filter)
	if err != nil {
		return notificationmodel.Page{}, err
	}
	page, err := s.notificationRepo.List(ctx, readerID, types, cursor, newSince, helper.NormalizeLimit(limit, 20))
	for i := range page.Items {
		if avatar := page.Items[i].ActorAvatar; avatar != "" {
			page.Items[i].ActorAvatar = s.storageUsecase.GetURL(avatar)
		}
	}
	return page, err
}

func (s *NotificationService) CountNew(ctx context.Context, readerID uint) (int, error) {
	return s.notificationRepo.CountNew(ctx, readerID)
}

func (s *NotificationService) MarkRead(ctx context.Context, readerID uint) error {
	return s.notificationRepo.MarkRead(ctx, readerID)
}

func (s *NotificationService) Delete(id, readerID uint) error {
	return s.notificationRepo.Delete(id, readerID)
}
