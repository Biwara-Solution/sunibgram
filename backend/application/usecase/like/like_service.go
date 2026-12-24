package likeuc

import (
	"context"
	"errors"

	"github.com/sunibgram/application/helper"
	likemodel "github.com/sunibgram/domain/model/like"
	notificationmodel "github.com/sunibgram/domain/model/notification"
	threadmodel "github.com/sunibgram/domain/model/thread"
	likerepoiface "github.com/sunibgram/domain/repository/like"
	threadrepoiface "github.com/sunibgram/domain/repository/thread"
	likesvciface "github.com/sunibgram/domain/service/like"
	notificationsvciface "github.com/sunibgram/domain/service/notification"
)

type LikeService struct {
	likeRepo     likerepoiface.ILikeRepository
	threadRepo   threadrepoiface.IThreadRepository
	notification notificationsvciface.INotificationService
}

func NewLikeService(
	likeRepo likerepoiface.ILikeRepository,
	threadRepo threadrepoiface.IThreadRepository,
	notification notificationsvciface.INotificationService,
) likesvciface.ILikeService {
	return &LikeService{
		likeRepo:     likeRepo,
		threadRepo:   threadRepo,
		notification: notification,
	}
}

func (s *LikeService) Like(userID, threadID uint) error {
	thread, err := s.threadRepo.FindVisible(userID, threadID)
	if err != nil {
		return err
	}
	threadID = thread.ThreadID
	exists, err := s.likeRepo.Exists(userID, threadID)
	if err != nil {
		return err
	}
	if exists {
		return nil
	}
	if err := s.likeRepo.Save(&likemodel.Like{UserID: userID, ThreadID: threadID}); err != nil {
		return err
	}
	helper.Notify(s.notification, notificationmodel.TypeLike, userID, threadID, thread.UserID)
	return nil
}

func (s *LikeService) Unlike(userID, threadID uint) error {
	thread, err := s.threadRepo.FindByID(threadID)
	if err != nil {
		return errors.New("thread not found")
	}
	if thread.Type == threadmodel.ThreadTypeRepost && thread.OriginalThreadID != nil {
		threadID = *thread.OriginalThreadID
	}
	exists, err := s.likeRepo.Exists(userID, threadID)
	if err != nil {
		return err
	}
	if !exists {
		return nil
	}
	if err := s.likeRepo.Delete(userID, threadID); err != nil {
		return err
	}
	return nil
}

func (s *LikeService) GetMyLikes(ctx context.Context, userID uint, cursor string, limit int) (*threadmodel.Page, error) {
	return s.threadRepo.List(ctx, userID, threadmodel.ListFilter{LikedByViewer: true}, cursor, helper.NormalizeLimit(limit, 20))
}
