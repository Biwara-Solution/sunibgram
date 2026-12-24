package followdto

import (
	utils "github.com/sunibgram/webapi/dto/_shared"
	threaddto "github.com/sunibgram/webapi/dto/thread"
)

type FollowUserResponse struct {
	utils.PersonResponse
	IsFollowing bool `json:"is_following"`
	FollowsYou  bool `json:"follows_you"`
}

type PaginatedFollowUsersResponse struct {
	Data []FollowUserResponse `json:"data"`
	Meta threaddto.FeedMeta   `json:"meta"`
}
