package userblockuc

import (
	"errors"

	"github.com/sunibgram/application/helper"
	usermodel "github.com/sunibgram/domain/model/user"
	followrepoiface "github.com/sunibgram/domain/repository/follow"
	userrepoiface "github.com/sunibgram/domain/repository/user"
	userblockrepoiface "github.com/sunibgram/domain/repository/user_block"
	userblocksvciface "github.com/sunibgram/domain/service/user_block"
)

type UserBlockService struct {
	blockRepo  userblockrepoiface.IUserBlockRepository
	userRepo   userrepoiface.IUserRepository
	followRepo followrepoiface.IFollowRepository
}

func NewUserBlockService(
	blockRepo userblockrepoiface.IUserBlockRepository,
	userRepo userrepoiface.IUserRepository,
	followRepo followrepoiface.IFollowRepository,
) userblocksvciface.IUserBlockService {
	return &UserBlockService{blockRepo: blockRepo, userRepo: userRepo, followRepo: followRepo}
}

func (s *UserBlockService) Block(blockerID, blockedID uint) error {
	if blockerID == blockedID {
		return errors.New("cannot block yourself")
	}
	if _, err := s.userRepo.FindByID(blockedID); err != nil {
		return errors.New("user not found")
	}
	if err := s.blockRepo.Block(blockerID, blockedID); err != nil {
		return err
	}
	// Auto-unfollow in both directions; ignore "not following" errors.
	_ = s.followRepo.Unfollow(blockerID, blockedID)
	_ = s.followRepo.Unfollow(blockedID, blockerID)
	return nil
}

func (s *UserBlockService) Unblock(blockerID, blockedID uint) error {
	return s.blockRepo.Unblock(blockerID, blockedID)
}

func (s *UserBlockService) IsBlocked(viewerID, targetID uint) (bool, error) {
	return s.blockRepo.IsBlocked(viewerID, targetID)
}

// GetBlockedUsers reads one page of them, the latest first.
// shortcut: all their ids are read for each page, page them in SQL if people have thousands.
func (s *UserBlockService) GetBlockedUsers(userID uint, page, limit int) ([]usermodel.User, error) {
	ids, err := s.blockRepo.GetBlockedIDs(userID)
	if err != nil {
		return nil, err
	}
	return helper.PeoplePage(s.userRepo, ids, page, limit)
}
