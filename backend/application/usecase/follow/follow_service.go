package followuc

import (
	"context"
	"errors"

	"github.com/sunibgram/application/helper"
	usermodel "github.com/sunibgram/domain/model/user"
	userstatmodel "github.com/sunibgram/domain/model/user_stat"
	followrepoiface "github.com/sunibgram/domain/repository/follow"
	userrepoiface "github.com/sunibgram/domain/repository/user"
	userblockrepoiface "github.com/sunibgram/domain/repository/user_block"
	usersettingsrepoiface "github.com/sunibgram/domain/repository/user_settings"
	followsvciface "github.com/sunibgram/domain/service/follow"
	notificationsvciface "github.com/sunibgram/domain/service/notification"
)

type FollowService struct {
	followRepo   followrepoiface.IFollowRepository
	userRepo     userrepoiface.IUserRepository
	blockRepo    userblockrepoiface.IUserBlockRepository
	settingsRepo usersettingsrepoiface.IUserSettingsRepository
	notification notificationsvciface.INotificationService
}

func NewFollowService(
	followRepo followrepoiface.IFollowRepository,
	userRepo userrepoiface.IUserRepository,
	blockRepo userblockrepoiface.IUserBlockRepository,
	settingsRepo usersettingsrepoiface.IUserSettingsRepository,
	notification notificationsvciface.INotificationService,
) followsvciface.IFollowService {
	return &FollowService{followRepo: followRepo, userRepo: userRepo, blockRepo: blockRepo, settingsRepo: settingsRepo, notification: notification}
}

func (s *FollowService) Follow(followerID, followingID uint) (bool, error) {
	if _, err := s.userRepo.FindByID(followingID); err != nil {
		return false, errors.New("user not found")
	}
	// Cannot follow someone in a mutual block relationship (re-follow guard).
	if s.blockRepo != nil {
		blocked, err := s.blockRepo.IsBlocked(followerID, followingID)
		if err != nil {
			return false, err
		}
		if blocked {
			return false, errors.New("blocked")
		}
	}
	private, err := s.settingsRepo.IsUserPrivate(context.Background(), followingID)
	if err != nil {
		return false, err
	}
	if private {
		following, err := s.followRepo.GetFollowingSet(context.Background(), followerID, []uint{followingID})
		if err != nil {
			return false, err
		}
		if following[followingID] {
			return false, errors.New("already following")
		}
		isNew, err := s.followRepo.Request(followerID, followingID)
		if err != nil {
			return false, err
		}
		if isNew {
			helper.SendInteractionNotification(s.notification, "follow_request", "asked to follow you", followerID, followingID, followingID)
		}
		return true, nil
	}
	if err := s.followRepo.Follow(followerID, followingID); err != nil {
		return false, err
	}
	helper.SendInteractionNotification(s.notification, "follow", "started following you", followerID, followingID, followingID)
	return false, nil
}

func (s *FollowService) AcceptRequest(targetID, requesterID uint) error {
	if err := s.followRepo.AcceptRequest(targetID, requesterID); err != nil {
		return err
	}
	helper.SendInteractionNotification(s.notification, "follow_accepted", "accepted your follow request", targetID, requesterID, targetID)
	return nil
}

func (s *FollowService) DeclineRequest(targetID, requesterID uint) error {
	return s.followRepo.DropRequest(requesterID, targetID)
}

func (s *FollowService) Requests(targetID uint, page, limit int) ([]usermodel.User, int64, error) {
	page, limit = helper.NormalizePageLimit(page, limit, 20)
	return s.followRepo.Requests(targetID, page, limit)
}

func (s *FollowService) RequestedIDs(requesterID uint) ([]uint, error) {
	return s.followRepo.RequestedIDs(requesterID)
}

func (s *FollowService) Relations(viewerID uint, ids []uint) (map[uint]bool, map[uint]bool, error) {
	following, err := s.followRepo.GetFollowingSet(context.Background(), viewerID, ids)
	if err != nil {
		return nil, nil, err
	}
	followers, err := s.followRepo.FollowersAmong(context.Background(), viewerID, ids)
	return following, followers, err
}

// canSeeList: the people around a private account are as private as its posts.
func (s *FollowService) canSeeList(viewerID, userID uint) error {
	if _, err := s.userRepo.FindByID(userID); err != nil {
		return errors.New("user not found")
	}
	if viewerID == userID {
		return nil
	}
	private, err := s.settingsRepo.IsUserPrivate(context.Background(), userID)
	if err != nil || !private {
		return err
	}
	following, err := s.followRepo.GetFollowingSet(context.Background(), viewerID, []uint{userID})
	if err != nil {
		return err
	}
	if !following[userID] {
		return errors.New("this account is private")
	}
	return nil
}

func (s *FollowService) Unfollow(followerID, followingID uint) error {
	if err := s.followRepo.Unfollow(followerID, followingID); err != nil {
		return err
	}
	return nil
}

func (s *FollowService) GetStat(userID uint) (*userstatmodel.UserStat, error) {
	return s.followRepo.GetStat(userID)
}

func (s *FollowService) GetFollowing(viewerID, userID uint, page, limit int) ([]usermodel.User, int64, error) {
	if err := s.canSeeList(viewerID, userID); err != nil {
		return nil, 0, err
	}
	page, limit = helper.NormalizePageLimit(page, limit, 20)
	users, total, err := s.followRepo.GetFollowing(userID, page, limit)
	if err != nil {
		return nil, 0, err
	}
	return s.filterBlocked(viewerID, users), total, nil
}

func (s *FollowService) GetFollowers(viewerID, userID uint, page, limit int) ([]usermodel.User, int64, error) {
	if err := s.canSeeList(viewerID, userID); err != nil {
		return nil, 0, err
	}
	page, limit = helper.NormalizePageLimit(page, limit, 20)
	users, total, err := s.followRepo.GetFollowers(userID, page, limit)
	if err != nil {
		return nil, 0, err
	}
	return s.filterBlocked(viewerID, users), total, nil
}

// filterBlocked drops users in a mutual block relationship with the viewer.
// Filtered at the service layer (not the repo query) because the follow-list
// cache is keyed on the profile owner, not the viewer — a viewer-specific WHERE
// would poison the shared cache. total stays approximate, same precedent as
// private-account filtering. Page-bounded (≤20) so the per-user IsBlocked loop
// is cheap.
func (s *FollowService) filterBlocked(viewerID uint, users []usermodel.User) []usermodel.User {
	if s.blockRepo == nil || viewerID == 0 || len(users) == 0 {
		return users
	}
	out := make([]usermodel.User, 0, len(users))
	for _, u := range users {
		if u.UserID == viewerID {
			out = append(out, u)
			continue
		}
		blocked, err := s.blockRepo.IsBlocked(viewerID, u.UserID)
		if err == nil && blocked {
			continue
		}
		out = append(out, u)
	}
	return out
}
