package communityrepoiface

import (
	"gorm.io/gorm"

	communitymodel "github.com/sunibgram/domain/model/community"
)

type ICommunityRepository interface {
	SaveWithTx(tx *gorm.DB, community *communitymodel.Community) error
	Transaction(fn func(tx *gorm.DB) error) error
	FindByID(id uint) (*communitymodel.Community, error)
	ExistsByName(name string, excludeID *uint) (bool, error)
	UpdateWithTx(tx *gorm.DB, community *communitymodel.Community) error
	Delete(id uint) error
	// Forget drops everything that shows the name, category or privacy of the community. Call it when
	// the change is saved.
	Forget(id uint)
}
