package communityrulerepo

import (
	"gorm.io/gorm"

	communityrulemodel "github.com/sunibgram/domain/model/community_rule"
	communityrulerepoiface "github.com/sunibgram/domain/repository/community_rule"
)

type communityRuleRepository struct {
	writeDB *gorm.DB
	readDB  *gorm.DB
}

func NewCommunityRuleRepository(writeDB, readDB *gorm.DB) communityrulerepoiface.ICommunityRuleRepository {
	return &communityRuleRepository{writeDB: writeDB, readDB: readDB}
}

func (r *communityRuleRepository) ListByCommunity(communityID uint) ([]communityrulemodel.CommunityRule, error) {
	var rules []communityrulemodel.CommunityRule
	if err := r.readDB.Where("community_id = ?", communityID).Order("order_num ASC").Find(&rules).Error; err != nil {
		return nil, err
	}
	return rules, nil
}

func (r *communityRuleRepository) ListByIDsAndCommunity(communityID uint, ids []uint) ([]communityrulemodel.CommunityRule, error) {
	if len(ids) == 0 {
		return nil, nil
	}
	var rules []communityrulemodel.CommunityRule
	if err := r.readDB.Where("community_id = ? AND id IN ?", communityID, ids).Find(&rules).Error; err != nil {
		return nil, err
	}
	return rules, nil
}
