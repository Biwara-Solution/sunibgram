package likeuc

import (
	"errors"
	"time"

	"github.com/sunibgram/application/helper"
	likemodel "github.com/sunibgram/domain/model/like"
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
	s.threadRepo.InvalidateThread(threadID)
	if wrapperIDs, err := s.threadRepo.RepostWrapperIDsByOriginal(threadID); err == nil {
		for _, wid := range wrapperIDs {
			s.threadRepo.InvalidateThread(wid)
		}
	}
	helper.SendInteractionNotification(s.notification, "like", "liked your thread", userID, thread.UserID, threadID)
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
	s.threadRepo.InvalidateThread(threadID)
	if wrapperIDs, err := s.threadRepo.RepostWrapperIDsByOriginal(threadID); err == nil {
		for _, wid := range wrapperIDs {
			s.threadRepo.InvalidateThread(wid)
		}
	}
	return nil
}

func (s *LikeService) IsLiked(userID, threadID uint) bool {
	ok, _ := s.likeRepo.Exists(userID, threadID)
	return ok
}

func (s *LikeService) AreThreadsLiked(userID uint, threadIDs []uint) (map[uint]bool, error) {
	return s.likeRepo.AreThreadsLiked(userID, threadIDs)
}

func (s *LikeService) AllLikedThreadIDs(userID uint) ([]uint, error) {
	return s.likeRepo.AllLikedThreadIDs(userID)
}

func (s *LikeService) GetMyLikes(userID uint, page, limit int) ([]threadmodel.Thread, []time.Time, int64, error) {
	page, limit = helper.NormalizePageLimit(page, limit, 20)
	return s.likeRepo.FindByUserID(userID, page, limit)
}
