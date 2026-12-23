package followrepoiface

import (
	"context"

	exploremodel "github.com/sunibgram/domain/model/explore"
	usermodel "github.com/sunibgram/domain/model/user"
	userstatmodel "github.com/sunibgram/domain/model/user_stat"
)

type IFollowRepository interface {
	Follow(followerID, followingID uint) error
	// Unfollow also takes back a request that still waits.
	Unfollow(followerID, followingID uint) error
	// Request asks to follow a private account. It is false when nothing new was asked.
	Request(requesterID, targetID uint) (bool, error)
	AcceptRequest(targetID, requesterID uint) error
	DropRequest(requesterID, targetID uint) error
	// Requests lists the people who wait for targetID, newest first.
	Requests(targetID uint, page, limit int) ([]usermodel.User, int64, error)
	RequestedIDs(requesterID uint) ([]uint, error)
	RequesterIDs(targetID uint) ([]uint, error)
	// FollowersAmong reports which of ids follow userID.
	FollowersAmong(ctx context.Context, userID uint, ids []uint) (map[uint]bool, error)
	// FollowedByNames names people the viewer follows who follow targetID.
	FollowedByNames(viewerID, targetID uint, limit int) ([]string, error)
	Exists(followerID, followingID uint) (bool, error)
	GetFollowingSet(ctx context.Context, followerID uint, targetIDs []uint) (map[uint]bool, error)
	SearchMentionUsers(ctx context.Context, requesterID uint, query string) ([]exploremodel.ExploreUserResult, error)
	SearchMutualFollowIDs(ctx context.Context, viewerID uint, query string, limit int) ([]uint, error)
	HydrateCompareUsers(ctx context.Context, ids []uint) ([]exploremodel.ExploreUserResult, error)
	IsMutualFollow(ctx context.Context, viewerID, targetID uint) (bool, error)
	GetStat(userID uint) (*userstatmodel.UserStat, error)
	GetFollowing(userID uint, page, limit int) ([]usermodel.User, int64, error)
	GetFollowers(userID uint, page, limit int) ([]usermodel.User, int64, error)
}
