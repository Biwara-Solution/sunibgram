package useruc

import (
	"strings"

	"github.com/sunibgram/application/helper"
	usermodel "github.com/sunibgram/domain/model/user"
	userrepoiface "github.com/sunibgram/domain/repository/user"
	usersvciface "github.com/sunibgram/domain/service/user"
)

type UserService struct {
	userRepo userrepoiface.IUserRepository
}

func NewUserService(userRepo userrepoiface.IUserRepository) usersvciface.IUserService {
	return &UserService{userRepo: userRepo}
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
