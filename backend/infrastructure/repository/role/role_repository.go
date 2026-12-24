package rolerepo

import (
	"gorm.io/gorm"

	rolemodel "github.com/sunibgram/domain/model/role"
	rolerepoiface "github.com/sunibgram/domain/repository/role"
	infrarepoShared "github.com/sunibgram/infrastructure/repository/_shared"
)

type RoleRepository struct {
	writeDB *gorm.DB
	readDB  *gorm.DB
}

func NewRoleRepository(writeDB *gorm.DB, readDB *gorm.DB) rolerepoiface.IRoleRepository {
	return &RoleRepository{writeDB: writeDB, readDB: readDB}
}

func (r *RoleRepository) Save(role *rolemodel.Role) error {
	return infrarepoShared.NameError(r.writeDB.Create(role).Error)
}

func (r *RoleRepository) FindByID(id uint) (*rolemodel.Role, error) {
	var role rolemodel.Role
	err := r.readDB.First(&role, id).Error
	return &role, err
}

func (r *RoleRepository) FindByName(name string) (*rolemodel.Role, error) {
	var role rolemodel.Role
	err := r.readDB.Where("name = ?", name).First(&role).Error
	return &role, err
}

func (r *RoleRepository) FindAll() ([]rolemodel.Role, error) {
	var roles []rolemodel.Role
	err := r.readDB.Order("role_id").Find(&roles).Error
	return roles, err
}

func (r *RoleRepository) Update(role *rolemodel.Role) error {
	return infrarepoShared.NameError(r.writeDB.Model(role).Update("name", role.Name).Error)
}

func (r *RoleRepository) Delete(id uint) error {
	return infrarepoShared.NameError(r.writeDB.Delete(&rolemodel.Role{}, id).Error)
}
