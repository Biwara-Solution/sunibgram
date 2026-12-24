package useruc

import (
	"strings"

	"github.com/sunibgram/application/helper"
	usermodel "github.com/sunibgram/domain/model/user"
	userprofilemodel "github.com/sunibgram/domain/model/user_profile"
	userstatmodel "github.com/sunibgram/domain/model/user_stat"
	followrepoiface "github.com/sunibgram/domain/repository/follow"
	userrepoiface "github.com/sunibgram/domain/repository/user"
	userprofilerepoiface "github.com/sunibgram/domain/repository/user_profile"
	usersvciface "github.com/sunibgram/domain/service/user"
)

type UserService struct {
	userRepo    userrepoiface.IUserRepository
	followRepo  followrepoiface.IFollowRepository
	profileRepo userprofilerepoiface.IUserProfileRepository
}

func NewUserService(userRepo userrepoiface.IUserRepository, followRepo followrepoiface.IFollowRepository, profileRepo userprofilerepoiface.IUserProfileRepository) usersvciface.IUserService {
	return &UserService{userRepo: userRepo, followRepo: followRepo, profileRepo: profileRepo}
}

func (s *UserService) FindForAdmin(query, role string, page, limit int) ([]usermodel.User, int64, error) {
	page, limit = helper.NormalizePageLimit(page, limit, 20)
	return s.userRepo.FindForAdmin(strings.TrimSpace(query), role, page, limit)
}

func (s *UserService) CountActivity(userID uint) (posts, reports int, err error) {
	return s.userRepo.CountActivity(userID)
}

func (s *UserService) GetByID(id uint) (*usermodel.User, error) {
	return s.userRepo.FindByID(id)
}

func (s *UserService) GetProfile(userID uint) (*usermodel.User, *userstatmodel.UserStat, *userprofilemodel.UserProfile, error) {
	user, err := s.userRepo.FindByID(userID)
	if err != nil {
		return nil, nil, nil, err
	}
	stat, err := s.followRepo.GetStat(userID)
	if err != nil {
		return nil, nil, nil, err
	}
	profile, _ := s.profileRepo.FindByUserID(userID)
	if profile == nil {
		profile = &userprofilemodel.UserProfile{UserID: userID}
	}
	return user, stat, profile, nil
}

func (s *UserService) CountUsersByRole(roleName string) (int64, error) {
	return s.userRepo.CountByRoleName(roleName)
}
