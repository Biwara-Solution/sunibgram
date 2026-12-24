package communitypinrepoiface

import (
	communitypinmodel "github.com/sunibgram/domain/model/community_pin"
)

type ICommunityPinRepository interface {
	Pin(pin *communitypinmodel.UserCommunityPin) error
	Unpin(userID, communityID uint) error
	Exists(userID, communityID uint) (bool, error)
	CountByUser(userID uint) (int64, error)
}
