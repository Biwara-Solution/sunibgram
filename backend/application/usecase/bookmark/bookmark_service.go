package bookmarkuc

import (
	"context"
	"errors"

	"github.com/sunibgram/application/helper"
	bookmarkmodel "github.com/sunibgram/domain/model/bookmark"
	threadmodel "github.com/sunibgram/domain/model/thread"
	bookmarkrepoiface "github.com/sunibgram/domain/repository/bookmark"
	bookmarkcollectionrepoiface "github.com/sunibgram/domain/repository/bookmark_collection"
	threadrepoiface "github.com/sunibgram/domain/repository/thread"
	bookmarksvciface "github.com/sunibgram/domain/service/bookmark"
	notificationsvciface "github.com/sunibgram/domain/service/notification"
)

type BookmarkService struct {
	bookmarkRepo   bookmarkrepoiface.IBookmarkRepository
	threadRepo     threadrepoiface.IThreadRepository
	notification   notificationsvciface.INotificationService
	collectionRepo bookmarkcollectionrepoiface.IBookmarkCollectionRepository
}

func NewBookmarkService(
	bookmarkRepo bookmarkrepoiface.IBookmarkRepository,
	threadRepo threadrepoiface.IThreadRepository,
	notification notificationsvciface.INotificationService,
	collectionRepo bookmarkcollectionrepoiface.IBookmarkCollectionRepository,
) bookmarksvciface.IBookmarkService {
	return &BookmarkService{
		bookmarkRepo:   bookmarkRepo,
		threadRepo:     threadRepo,
		notification:   notification,
		collectionRepo: collectionRepo,
	}
}

func (s *BookmarkService) Bookmark(userID, threadID uint) (uint, error) {
	thread, err := s.threadRepo.FindVisible(userID, threadID)
	if err != nil {
		return 0, err
	}
	threadID = thread.ThreadID
	exists, err := s.bookmarkRepo.Exists(userID, threadID)
	if err != nil {
		return 0, err
	}
	if exists {
		return threadID, nil
	}
	if err := s.bookmarkRepo.Save(&bookmarkmodel.Bookmark{UserID: userID, ThreadID: threadID}); err != nil {
		return 0, err
	}
	helper.SendInteractionNotification(s.notification, "bookmark", "bookmarked your thread", userID, thread.UserID, threadID)
	return threadID, nil
}

func (s *BookmarkService) Unbookmark(userID, threadID uint) error {
	thread, err := s.threadRepo.FindByID(threadID)
	if err != nil {
		return errors.New("thread not found")
	}
	if thread.Type == threadmodel.ThreadTypeRepost && thread.OriginalThreadID != nil {
		threadID = *thread.OriginalThreadID
	}
	exists, err := s.bookmarkRepo.Exists(userID, threadID)
	if err != nil {
		return err
	}
	if !exists {
		return nil
	}
	if err := s.bookmarkRepo.Delete(userID, threadID); err != nil {
		return err
	}
	if s.collectionRepo != nil {
		_ = s.collectionRepo.RemoveItemsByBookmark(userID, threadID)
	}
	return nil
}

func (s *BookmarkService) GetMyBookmarks(ctx context.Context, userID uint, cursor string, limit int) (*threadmodel.Page, error) {
	return s.threadRepo.List(ctx, userID, threadmodel.ListFilter{SavedByViewer: true}, cursor, helper.NormalizeLimit(limit, 20))
}
