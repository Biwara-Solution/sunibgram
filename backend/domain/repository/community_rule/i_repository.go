package communityrulerepoiface

import (
	communityrulemodel "github.com/sunibgram/domain/model/community_rule"
)

type ICommunityRuleRepository interface {
	ListByCommunity(communityID uint) ([]communityrulemodel.CommunityRule, error)
	ListByIDsAndCommunity(communityID uint, ids []uint) ([]communityrulemodel.CommunityRule, error)
}
