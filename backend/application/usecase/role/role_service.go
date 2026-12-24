package roleuc

import (
	"errors"
	"strings"
	"unicode/utf8"

	rolemodel "github.com/sunibgram/domain/model/role"
	rolerepoiface "github.com/sunibgram/domain/repository/role"
	rolesvciface "github.com/sunibgram/domain/service/role"
)

type RoleService struct {
	roleRepo rolerepoiface.IRoleRepository
}

func NewRoleService(roleRepo rolerepoiface.IRoleRepository) rolesvciface.IRoleService {
	return &RoleService{roleRepo: roleRepo}
}

func (s *RoleService) Create(role *rolemodel.Role) error {
	if err := checkName(role); err != nil {
		return err
	}
	return s.roleRepo.Save(role)
}

func checkName(role *rolemodel.Role) error {
	role.Name = strings.TrimSpace(role.Name)
	if role.Name == "" {
		return errors.New("role name is required")
	}
	if utf8.RuneCountInString(role.Name) > 50 {
		return errors.New("name must be 50 characters or less")
	}
	return nil
}

func (s *RoleService) GetAll() ([]rolemodel.Role, error) {
	return s.roleRepo.FindAll()
}

func (s *RoleService) GetByID(id uint) (*rolemodel.Role, error) {
	return s.roleRepo.FindByID(id)
}

func (s *RoleService) Update(role *rolemodel.Role) error {
	if err := checkName(role); err != nil {
		return err
	}
	if err := s.canChange(role.RoleID); err != nil {
		return err
	}
	return s.roleRepo.Update(role)
}

func (s *RoleService) Delete(id uint) error {
	if err := s.canChange(id); err != nil {
		return err
	}
	return s.roleRepo.Delete(id)
}

// canChange protects the roles the code looks up by name: without "user" nobody can sign up, and
// without "admin" nobody can open the admin again.
func (s *RoleService) canChange(id uint) error {
	role, err := s.roleRepo.FindByID(id)
	if err != nil {
		return errors.New("role not found")
	}
	if role.IsBuiltIn() {
		return errors.New("this role cannot be changed")
	}
	return nil
}
