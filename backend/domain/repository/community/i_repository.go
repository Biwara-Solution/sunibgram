package communityrepoiface

import (
	communitymodel "github.com/sunibgram/domain/model/community"
)

type ICommunityRepository interface {
	// Create saves the community with its rules, and its owner as the first admin.
	Create(community *communitymodel.Community, rules []string) error
	FindByID(id uint) (*communitymodel.Community, error)
	ExistsByName(name string, excludeID *uint) (bool, error)
	// Update keeps these rules, in this order, and puts the new ones after them.
	Update(community *communitymodel.Community, keepRules []uint, newRules []string) error
	Delete(id uint) error
}
