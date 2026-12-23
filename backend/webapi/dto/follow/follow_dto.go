package followdto

import (
	threaddto "github.com/sunibgram/webapi/dto/thread"
)

type FollowUserResponse struct {
	UserID    uint   `json:"user_id"`
	Name      string `json:"name"`
	UserName  string `json:"username"`
	AvatarURL string `json:"avatar_url"`
}

type PaginatedFollowUsersResponse struct {
	Data []FollowUserResponse `json:"data"`
	Meta threaddto.FeedMeta   `json:"meta"`
}
