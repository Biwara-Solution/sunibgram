package threadpinuc

import (
	"errors"

	threadmodel "github.com/sunibgram/domain/model/thread"
	threadrepoiface "github.com/sunibgram/domain/repository/thread"
	threadpinrepoiface "github.com/sunibgram/domain/repository/thread_pin"
	threadpinsvciface "github.com/sunibgram/domain/service/thread_pin"
)

type ThreadPinService struct {
	threadPinRepo threadpinrepoiface.IThreadPinRepository
	threadRepo    threadrepoiface.IThreadRepository
}

func NewThreadPinService(threadPinRepo threadpinrepoiface.IThreadPinRepository, threadRepo threadrepoiface.IThreadRepository) threadpinsvciface.IThreadPinService {
	return &ThreadPinService{threadPinRepo: threadPinRepo, threadRepo: threadRepo}
}

func (s *ThreadPinService) Pin(userID, threadID uint) error {
	thread, err := s.threadRepo.FindByID(threadID)
	if err != nil {
		return errors.New("thread not found")
	}
	if thread.UserID != userID {
		return errors.New("forbidden")
	}

	if thread.Type != threadmodel.ThreadTypePost || thread.IsDayPost() {
		return errors.New("only a post that stays can be pinned")
	}
	return s.threadPinRepo.Pin(userID, threadID)
}

func (s *ThreadPinService) Unpin(userID, threadID uint) error {
	return s.threadPinRepo.Unpin(userID, threadID)
}

func (s *ThreadPinService) PinnedThreadID(userID uint) (uint, error) {
	return s.threadPinRepo.PinnedBy(userID)
}
