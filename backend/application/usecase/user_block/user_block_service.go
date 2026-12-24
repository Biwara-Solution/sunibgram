package userblockuc

import (
	"errors"
	chatroomrepoiface "github.com/sunibgram/domain/repository/chat_room"
	sockethubsvciface "github.com/sunibgram/domain/service/socket_hub"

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
	roomRepo   chatroomrepoiface.IChatRoomRepository
	hub        sockethubsvciface.IHub
}

func NewUserBlockService(
	blockRepo userblockrepoiface.IUserBlockRepository,
	userRepo userrepoiface.IUserRepository,
	followRepo followrepoiface.IFollowRepository,
	roomRepo chatroomrepoiface.IChatRoomRepository,
	hub sockethubsvciface.IHub,
) userblocksvciface.IUserBlockService {
	return &UserBlockService{blockRepo: blockRepo, userRepo: userRepo, followRepo: followRepo, roomRepo: roomRepo, hub: hub}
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
	s.conversationChanged(blockerID, blockedID)
	return nil
}

// conversationChanged makes an open conversation of the two show at once whether they can write.
func (s *UserBlockService) conversationChanged(a, b uint) {
	if room, err := s.roomRepo.FindPrivateRoom(a, b); err == nil && room != nil {
		s.hub.Send([]uint{a, b}, "room:changed", map[string]uint{"room_id": room.RoomID})
	}
}

func (s *UserBlockService) Unblock(blockerID, blockedID uint) error {
	if err := s.blockRepo.Unblock(blockerID, blockedID); err != nil {
		return err
	}
	s.conversationChanged(blockerID, blockedID)
	return nil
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
