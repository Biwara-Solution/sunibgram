package userblockdto

import (
	threaddto "github.com/sunibgram/webapi/dto/thread"
)

type BlockedUserResponse struct {
	UserID    uint   `json:"user_id"`
	Name      string `json:"name"`
	UserName  string `json:"username"`
	AvatarURL string `json:"avatar_url"`
}

type PaginatedBlockedUsersResponse struct {
	Data []BlockedUserResponse `json:"data"`
	Meta threaddto.FeedMeta    `json:"meta"`
}
