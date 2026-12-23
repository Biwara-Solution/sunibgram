package notificationuc

import (
	"context"
	"errors"
	"strings"
	"sync"

	"github.com/sunibgram/application/helper"
	storageuc "github.com/sunibgram/application/usecase/storage"
	facultymodel "github.com/sunibgram/domain/model/faculty"
	notificationmodel "github.com/sunibgram/domain/model/notification"
	usermodel "github.com/sunibgram/domain/model/user"
	userprofilemodel "github.com/sunibgram/domain/model/user_profile"
	notificationrepoiface "github.com/sunibgram/domain/repository/notification"
	notificationusermuterepoiface "github.com/sunibgram/domain/repository/notification_user_mute"
	userrepoiface "github.com/sunibgram/domain/repository/user"
	userfacultyrepoiface "github.com/sunibgram/domain/repository/user_faculty"
	userprofilerepoiface "github.com/sunibgram/domain/repository/user_profile"
	notificationsvciface "github.com/sunibgram/domain/service/notification"
	sockethubsvciface "github.com/sunibgram/domain/service/socket_hub"
)

type NotificationService struct {
	notificationRepo notificationrepoiface.INotificationRepository
	userRepo         userrepoiface.IUserRepository
	profileRepo      userprofilerepoiface.IUserProfileRepository
	userFacultyRepo  userfacultyrepoiface.IUserFacultyRepository
	storageUsecase   *storageuc.StorageUsecase
	hub              sockethubsvciface.IHub
	muteRepo         notificationusermuterepoiface.INotificationUserMuteRepository
}

func NewNotificationService(
	notificationRepo notificationrepoiface.INotificationRepository,
	userRepo userrepoiface.IUserRepository,
	profileRepo userprofilerepoiface.IUserProfileRepository,
	userFacultyRepo userfacultyrepoiface.IUserFacultyRepository,
	storageUsecase *storageuc.StorageUsecase,
	hub sockethubsvciface.IHub,
	muteRepo notificationusermuterepoiface.INotificationUserMuteRepository,
) notificationsvciface.INotificationService {
	return &NotificationService{
		notificationRepo: notificationRepo,
		userRepo:         userRepo,
		profileRepo:      profileRepo,
		userFacultyRepo:  userFacultyRepo,
		storageUsecase:   storageUsecase,
		hub:              hub,
		muteRepo:         muteRepo,
	}
}

func (s *NotificationService) SendNotification(input notificationsvciface.CreateNotificationInput) error {
	input.Type = strings.TrimSpace(input.Type)
	input.Message = strings.TrimSpace(input.Message)
	if input.Type == "" {
		return errors.New("notification type is required")
	}
	if input.Message == "" {
		return errors.New("message is required")
	}
	if input.SenderUserID == 0 || input.RecipientUserID == 0 {
		return errors.New("sender_user_id and recipient_user_id are required")
	}
	if s.muteRepo != nil {
		if muted, mErr := s.muteRepo.IsMuted(input.RecipientUserID, input.SenderUserID); mErr == nil && muted {
			return nil // recipient muted the actor — silently skip
		}
	}
	if _, err := s.userRepo.FindByID(input.RecipientUserID); err != nil {
		return errors.New("recipient user not found")
	}

	actor, err := s.senderProfile(input.SenderUserID)
	if err != nil {
		return err
	}

	notification := &notificationmodel.Notification{
		Type:            input.Type,
		Message:         input.Message,
		SenderUserID:    input.SenderUserID,
		RecipientUserID: input.RecipientUserID,
		ReferenceID:     input.ReferenceID,
	}
	if err := s.notificationRepo.Save(notification); err != nil {
		return err
	}

	if s.hub != nil {
		s.hub.Send([]uint{input.RecipientUserID}, "notification:new", notificationsvciface.NotificationListItem{
			Notification: notification,
			Actor:        actor,
			Data:         input.Data,
		})
	}
	return nil
}

func (s *NotificationService) GetNotificationsByRecipientUserID(recipientUserID string, limit, offset int) ([]notificationsvciface.NotificationListItem, error) {
	if recipientUserID == "" {
		return nil, errors.New("recipient user id is required")
	}
	_, limit = helper.NormalizePageLimit(1, limit, 20)
	if offset < 0 {
		offset = 0
	}
	notifications, err := s.notificationRepo.GetNotificationsByRecipientUserID(context.Background(), recipientUserID, limit, offset)
	if err != nil {
		return nil, err
	}

	senders, err := s.senderProfilesByUserID(notifications)
	if err != nil {
		return nil, err
	}

	items := make([]notificationsvciface.NotificationListItem, len(notifications))
	for i := range notifications {
		items[i] = notificationsvciface.NotificationListItem{
			Notification: &notifications[i],
			Actor:        senders[notifications[i].SenderUserID],
		}
	}
	return items, nil
}

func (s *NotificationService) DeleteNotification(id, requesterID uint, isAdmin bool) error {
	notification, err := s.notificationRepo.FindByID(id)
	if err != nil {
		return errors.New("notification not found")
	}
	if !isAdmin && notification.SenderUserID != requesterID && notification.RecipientUserID != requesterID {
		return errors.New("forbidden")
	}
	return s.notificationRepo.Delete(id)
}

func (s *NotificationService) senderProfilesByUserID(notifications []notificationmodel.Notification) (map[uint]*notificationmodel.NotificationSender, error) {
	ids := make([]uint, 0, len(notifications))
	seen := make(map[uint]struct{}, len(notifications))
	for i := range notifications {
		userID := notifications[i].SenderUserID
		if _, ok := seen[userID]; ok {
			continue
		}
		seen[userID] = struct{}{}
		ids = append(ids, userID)
	}
	if len(ids) == 0 {
		return map[uint]*notificationmodel.NotificationSender{}, nil
	}

	var wg sync.WaitGroup
	var (
		users            []usermodel.User
		profiles         []userprofilemodel.UserProfile
		userFaculties    []usermodel.UserFaculty
		uErr, pErr, fErr error
	)
	wg.Add(3)
	go func() {
		defer wg.Done()
		users, uErr = s.userRepo.FindByIDs(ids)
	}()
	go func() {
		defer wg.Done()
		profiles, pErr = s.profileRepo.FindByUserIDs(ids)
	}()
	go func() {
		defer wg.Done()
		userFaculties, fErr = s.userFacultyRepo.FindByUserIDs(ids)
	}()
	wg.Wait()
	if uErr != nil {
		return nil, uErr
	}
	if pErr != nil {
		return nil, pErr
	}
	if fErr != nil {
		return nil, fErr
	}

	profilesByUserID := make(map[uint]userprofilemodel.UserProfile, len(profiles))
	for i := range profiles {
		profilesByUserID[profiles[i].UserID] = profiles[i]
	}

	facultiesByUserID := make(map[uint]*facultymodel.Faculty, len(userFaculties))
	for i := range userFaculties {
		facultiesByUserID[userFaculties[i].UserID] = &userFaculties[i].Faculty
	}

	senders := make(map[uint]*notificationmodel.NotificationSender, len(users))
	for i := range users {
		var avatarURL string
		if profile, ok := profilesByUserID[users[i].UserID]; ok && profile.AvatarObjectName != "" {
			avatarURL = s.storageUsecase.GetURL(profile.AvatarObjectName)
		}

		sender := &notificationmodel.NotificationSender{
			UserID:    users[i].UserID,
			Username:  users[i].UserName,
			Name:      users[i].Name,
			AvatarURL: avatarURL,
			Faculty:   facultiesByUserID[users[i].UserID],
		}
		senders[users[i].UserID] = sender
		_ = s.notificationRepo.SetSenderCache(sender)
	}

	for _, id := range ids {
		if _, ok := senders[id]; !ok {
			return nil, errors.New("sender user not found")
		}
	}
	return senders, nil
}

func (s *NotificationService) senderProfile(userID uint) (*notificationmodel.NotificationSender, error) {
	if sender, err := s.notificationRepo.GetSenderCache(userID); err == nil {
		return sender, nil
	}

	user, err := s.userRepo.FindByID(userID)
	if err != nil {
		return nil, errors.New("sender user not found")
	}

	var avatarURL string
	profile, _ := s.profileRepo.FindByUserID(userID)
	if profile != nil && profile.AvatarObjectName != "" {
		avatarURL = s.storageUsecase.GetURL(profile.AvatarObjectName)
	}

	var faculty *facultymodel.Faculty
	userFaculty, _ := s.userFacultyRepo.FindByUserID(userID)
	if userFaculty != nil {
		faculty = &userFaculty.Faculty
	}

	sender := &notificationmodel.NotificationSender{
		UserID:    user.UserID,
		Username:  user.UserName,
		Name:      user.Name,
		AvatarURL: avatarURL,
		Faculty:   faculty,
	}
	_ = s.notificationRepo.SetSenderCache(sender)
	return sender, nil
}
