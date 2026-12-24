package bookmarkuc

import (
	"context"
	"errors"

	"github.com/sunibgram/application/helper"
	bookmarkmodel "github.com/sunibgram/domain/model/bookmark"
	threadmodel "github.com/sunibgram/domain/model/thread"
	bookmarkrepoiface "github.com/sunibgram/domain/repository/bookmark"
	threadrepoiface "github.com/sunibgram/domain/repository/thread"
	bookmarksvciface "github.com/sunibgram/domain/service/bookmark"
)

type BookmarkService struct {
	bookmarkRepo bookmarkrepoiface.IBookmarkRepository
	threadRepo   threadrepoiface.IThreadRepository
}

func NewBookmarkService(
	bookmarkRepo bookmarkrepoiface.IBookmarkRepository,
	threadRepo threadrepoiface.IThreadRepository,
) bookmarksvciface.IBookmarkService {
	return &BookmarkService{
		bookmarkRepo: bookmarkRepo,
		threadRepo:   threadRepo,
	}
}

func (s *BookmarkService) Bookmark(userID, threadID uint) (uint, error) {
	thread, err := s.threadRepo.FindVisible(userID, threadID)
	if err != nil {
		return 0, err
	}
	// Saved posts are private, so the author gets no notice.
	return thread.ThreadID, s.bookmarkRepo.Save(&bookmarkmodel.Bookmark{UserID: userID, ThreadID: thread.ThreadID})
}

func (s *BookmarkService) Unbookmark(userID, threadID uint) error {
	thread, err := s.threadRepo.FindByID(threadID)
	if err != nil {
		return errors.New("thread not found")
	}
	if thread.Type == threadmodel.ThreadTypeRepost && thread.OriginalThreadID != nil {
		threadID = *thread.OriginalThreadID
	}
	return s.bookmarkRepo.Delete(userID, threadID)
}

func (s *BookmarkService) GetMyBookmarks(ctx context.Context, userID uint, cursor string, limit int) (*threadmodel.Page, error) {
	return s.threadRepo.List(ctx, userID, threadmodel.ListFilter{SavedByViewer: true}, cursor, helper.NormalizeLimit(limit, 20))
}
