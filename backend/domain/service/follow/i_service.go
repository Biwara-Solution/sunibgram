package followsvciface

import (
	usermodel "github.com/sunibgram/domain/model/user"
	userstatmodel "github.com/sunibgram/domain/model/user_stat"
)

type IFollowService interface {
	// Follow reports true when the account is private and the person now has to accept.
	Follow(followerID, followingID uint) (requested bool, err error)
	AcceptRequest(targetID, requesterID uint) error
	DeclineRequest(targetID, requesterID uint) error
	Requests(targetID uint, page, limit int) ([]usermodel.User, int64, error)
	RequestedIDs(requesterID uint) ([]uint, error)
	// Relations reports which of ids the viewer follows, and which follow the viewer.
	Relations(viewerID uint, ids []uint) (following, followers map[uint]bool, err error)
	Unfollow(followerID, followingID uint) error
	GetStat(userID uint) (*userstatmodel.UserStat, error)
	GetFollowing(viewerID, userID uint, page, limit int) ([]usermodel.User, int64, error)
	GetFollowers(viewerID, userID uint, page, limit int) ([]usermodel.User, int64, error)
}
