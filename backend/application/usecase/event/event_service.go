package eventuc

import (
	"context"
	"errors"
	"fmt"
	"mime/multipart"
	"path/filepath"
	"strings"
	"unicode/utf8"

	"github.com/sunibgram/application/helper"
	storageuc "github.com/sunibgram/application/usecase/storage"
	eventreviewmodel "github.com/sunibgram/domain/model/event_review"
	facultylocationmodel "github.com/sunibgram/domain/model/faculty_location"
	mediamodel "github.com/sunibgram/domain/model/media"
	notificationmodel "github.com/sunibgram/domain/model/notification"
	threadmodel "github.com/sunibgram/domain/model/thread"
	eventrepoiface "github.com/sunibgram/domain/repository/event"
	eventreviewrepoiface "github.com/sunibgram/domain/repository/event_review"
	facultylocationrepoiface "github.com/sunibgram/domain/repository/faculty_location"
	threadrepoiface "github.com/sunibgram/domain/repository/thread"
	eventsvciface "github.com/sunibgram/domain/service/event"
	eventactionconfirmationsvciface "github.com/sunibgram/domain/service/event_action_confirmation"
	notificationsvciface "github.com/sunibgram/domain/service/notification"
)

type EventService struct {
	eventRepo           eventrepoiface.IEventRepository
	eventReviewRepo     eventreviewrepoiface.IEventReviewRepository
	storageUsecase      *storageuc.StorageUsecase
	threadRepo          threadrepoiface.IThreadRepository
	auditSvc            eventactionconfirmationsvciface.IEventActionConfirmationService
	facultyLocationRepo facultylocationrepoiface.IFacultyLocationRepository
	notification        notificationsvciface.INotificationService
}

func NewEventService(
	eventRepo eventrepoiface.IEventRepository,
	eventReviewRepo eventreviewrepoiface.IEventReviewRepository,
	storageUsecase *storageuc.StorageUsecase,
	threadRepo threadrepoiface.IThreadRepository,
	auditSvc eventactionconfirmationsvciface.IEventActionConfirmationService,
	facultyLocationRepo facultylocationrepoiface.IFacultyLocationRepository,
	notification notificationsvciface.INotificationService,
) eventsvciface.IEventService {
	return &EventService{
		eventRepo:           eventRepo,
		eventReviewRepo:     eventReviewRepo,
		storageUsecase:      storageUsecase,
		threadRepo:          threadRepo,
		auditSvc:            auditSvc,
		facultyLocationRepo: facultyLocationRepo,
		notification:        notification,
	}
}

// validateAudience returns every campus once. "All Regions" is a campus of its own.
func (s *EventService) validateAudience(ids []uint) ([]uint, error) {
	seen := map[uint]bool{}
	out := make([]uint, 0, len(ids))
	for _, id := range ids {
		if id == 0 || seen[id] {
			continue
		}
		seen[id] = true
		ok, err := s.facultyLocationRepo.Exists(id)
		if err != nil {
			return nil, err
		}
		if !ok {
			return nil, errors.New("invalid audience region")
		}
		out = append(out, id)
	}
	return out, nil
}

func (s *EventService) GetAudienceByEventIDs(eventIDs []string) (map[string][]facultylocationmodel.FacultyLocation, error) {
	return s.eventRepo.FindAudienceByEventIDs(eventIDs)
}

// save checks the input, uploads the new files and calls store. Files that are not used any more
// are deleted: the new ones when store fails, the old ones when it worked.
func (s *EventService) save(ctx context.Context, event *threadmodel.Event, input eventsvciface.EventInput, store func(campusIDs []uint) error) error {
	event.Title, event.Description, event.Location = input.Title, input.Description, input.Location
	event.StartTime, event.EndTime = input.StartTime.UTC(), input.EndTime.UTC()
	if event.Type = strings.TrimSpace(input.Type); event.Type == "" {
		event.Type = threadmodel.EventUnofficial
	}
	if err := event.Check(); err != nil {
		return err
	}
	if event.Type == threadmodel.EventOfficial && len(event.Docs) == 0 && input.Document == nil {
		return errors.New("document is required")
	}
	campusIDs, err := s.validateAudience(input.CampusIDs)
	if err != nil {
		return err
	}
	if len(campusIDs) == 0 && event.ID == "" {
		return errors.New("at least one audience region is required")
	}

	oldBanner, oldDocs := event.BannerObjectName, event.Docs
	if input.Document != nil {
		if event.Docs, err = s.uploadDoc(ctx, input.Document); err != nil {
			return err
		}
	}
	if input.Banner != nil {
		if event.BannerObjectName, err = helper.UploadImage(ctx, s.storageUsecase, input.Banner, "event_banner"); err != nil {
			err = fmt.Errorf("banner upload failed: %w", err)
		}
	} else if input.ClearBanner {
		event.BannerObjectName = ""
	}
	if err == nil {
		err = store(campusIDs)
	}
	if err != nil {
		oldBanner, oldDocs, event.BannerObjectName, event.Docs = event.BannerObjectName, event.Docs, oldBanner, oldDocs
	}
	if oldBanner != "" && oldBanner != event.BannerObjectName {
		_ = s.storageUsecase.Delete(ctx, oldBanner)
	}
	if input.Document != nil {
		s.deleteDocs(ctx, oldDocs)
	}
	return err
}

func (s *EventService) Create(ctx context.Context, userID uint, input eventsvciface.EventInput) (*threadmodel.Event, error) {
	event := &threadmodel.Event{UserID: userID}
	return event, s.save(ctx, event, input, func(campusIDs []uint) error {
		event.Status = threadmodel.EventApproved
		if event.Type == threadmodel.EventOfficial {
			event.Status = threadmodel.EventPending
		}
		return s.eventRepo.Save(event, campusIDs)
	})
}

func (s *EventService) Update(ctx context.Context, id string, userID uint, input eventsvciface.EventInput) (*threadmodel.Event, error) {
	event, err := s.eventRepo.FindByID(id)
	if err != nil {
		return nil, errors.New("event not found")
	}
	if event.UserID != userID {
		return nil, errors.New("forbidden")
	}
	if !event.CanEdit() {
		return nil, errors.New("event can no longer be edited")
	}
	wasUnofficial := event.Type == threadmodel.EventUnofficial
	return event, s.save(ctx, event, input, func(campusIDs []uint) error {
		// What an admin approved or asked to change is checked again.
		if event.Status != threadmodel.EventApproved || !wasUnofficial || event.Type == threadmodel.EventOfficial {
			event.Status = threadmodel.EventPending
		}
		return s.eventRepo.Update(event, campusIDs)
	})
}

func (s *EventService) Delete(ctx context.Context, id string, userID uint, isAdmin bool) error {
	event, err := s.eventRepo.FindByID(id)
	if err != nil {
		return errors.New("event not found")
	}
	if event.UserID != userID && !isAdmin {
		return errors.New("forbidden")
	}
	if event.UserID == userID && event.Status == threadmodel.EventApproved && !event.IsOver() && event.ParticipantCount > 0 {
		if err := s.eventRepo.Cancel(id); err != nil {
			return err
		}
		helper.NotifyAboutEvent(s.notification, notificationmodel.TypeEventCancelled, id)
	} else {
		if err := s.eventRepo.Delete(id); err != nil {
			return err
		}
		if event.BannerObjectName != "" {
			_ = s.storageUsecase.Delete(ctx, event.BannerObjectName)
		}
		s.deleteDocs(ctx, event.Docs)
	}
	_ = s.auditSvc.RecordEventDeletion(ctx, id, userID, event.Title)
	return nil
}

func (s *EventService) Get(ctx context.Context, id string, viewerID uint, isAdmin bool) (*threadmodel.EventItem, error) {
	return s.eventRepo.Find(ctx, id, viewerID, isAdmin)
}

func (s *EventService) List(ctx context.Context, viewerID uint, filter threadmodel.EventFilter, page, limit int) ([]threadmodel.EventItem, error) {
	if err := filter.Validate(); err != nil {
		return nil, err
	}
	return s.eventRepo.List(ctx, viewerID, filter, page, limit)
}

func (s *EventService) GetThreads(ctx context.Context, viewerID uint, id, sort, cursor string, limit int) (*threadmodel.Page, error) {
	if _, err := s.eventRepo.Find(ctx, id, viewerID, false); err != nil {
		return nil, err
	}
	f := threadmodel.ListFilter{EventID: id, Types: []threadmodel.ThreadType{threadmodel.ThreadTypePost}}
	switch sort {
	case "", "latest":
	case "top":
		f.Sort = threadmodel.ListTop
	default:
		return nil, errors.New("invalid sort: use latest or top")
	}
	return s.threadRepo.List(ctx, viewerID, f, cursor, helper.NormalizeLimit(limit, 20))
}

func (s *EventService) GetAdminEvents(status, name string, page, limit int) ([]threadmodel.Event, map[string][]eventreviewmodel.EventReview, int64, error) {
	page, limit = helper.NormalizePageLimit(page, limit, 20)
	events, total, err := s.eventRepo.FindAdmin(strings.TrimSpace(status), strings.TrimSpace(name), page, limit)
	if err != nil {
		return nil, nil, 0, err
	}
	ids := make([]string, len(events))
	for i, event := range events {
		ids[i] = event.ID
	}
	reviews, err := s.eventReviewRepo.FindByEventIDs(ids)
	return events, reviews, total, err
}

func (s *EventService) GetReviews(eventID string) ([]eventreviewmodel.EventReview, error) {
	reviews, err := s.eventReviewRepo.FindByEventIDs([]string{eventID})
	return reviews[eventID], err
}

func (s *EventService) Approve(id string, adminID uint) error {
	return s.review(id, adminID, threadmodel.EventApproved, notificationmodel.TypeEventApproved, "", threadmodel.EventPending)
}

func (s *EventService) Decline(id string, adminID uint, reason string) error {
	if strings.TrimSpace(reason) == "" {
		return errors.New("reason is required")
	}
	return s.review(id, adminID, threadmodel.EventDeclined, notificationmodel.TypeEventDeclined, reason, threadmodel.EventPending)
}

func (s *EventService) RequestRevision(id string, adminID uint, note string) error {
	if strings.TrimSpace(note) == "" {
		return errors.New("note is required")
	}
	return s.review(id, adminID, threadmodel.EventRevision, notificationmodel.TypeEventRevision, note, threadmodel.EventPending, threadmodel.EventApproved)
}

func (s *EventService) review(id string, adminID uint, status, notice, note string, from ...string) error {
	note = strings.TrimSpace(note)
	if utf8.RuneCountInString(note) > 1000 {
		return errors.New("note must be 1000 characters or less")
	}
	if _, err := s.eventRepo.FindByID(id); err != nil {
		return errors.New("event not found")
	}
	changed, err := s.eventRepo.Review(id, adminID, status, note, from...)
	if err != nil {
		return err
	}
	if !changed {
		return errors.New("event is not waiting for this answer any more")
	}
	helper.NotifyAboutEvent(s.notification, notice, id)
	return nil
}

func (s *EventService) GetURL(objectName string) string {
	return s.storageUsecase.GetURL(objectName)
}

func (s *EventService) GeneratePresignedAttachmentURL(ctx context.Context, objectName string) (string, error) {
	return s.storageUsecase.GeneratePresignedURL(ctx, objectName)
}

func (s *EventService) uploadDoc(ctx context.Context, header *multipart.FileHeader) (threadmodel.EventDocs, error) {
	if err := mediamodel.ValidateUploadSize(header, mediamodel.MaxDocumentUploadSize); err != nil {
		return nil, err
	}
	if err := threadmodel.ValidateEventDocExt(header.Filename); err != nil {
		return nil, err
	}
	_, prefix, err := s.storageUsecase.ResolveBucketAndPrefix("document_event")
	if err != nil {
		return nil, err
	}
	f, err := header.Open()
	if err != nil {
		return nil, err
	}
	defer f.Close()
	if err := threadmodel.ValidateEventDocFile(header.Filename, f); err != nil {
		return nil, err
	}
	objName, err := s.storageUsecase.Upload(ctx, prefix, f, header)
	if err != nil {
		return nil, err
	}
	return threadmodel.EventDocs{{ObjectName: objName, Name: filepath.Base(header.Filename)}}, nil
}

func (s *EventService) deleteDocs(ctx context.Context, docs threadmodel.EventDocs) {
	for _, doc := range docs {
		_ = s.storageUsecase.Delete(ctx, doc.ObjectName)
	}
}
