package followdto

import (
	threaddto "github.com/sunibgram/webapi/dto/thread"
)

type FollowUserResponse struct {
	UserID      uint   `json:"user_id"`
	Name        string `json:"name"`
	UserName    string `json:"username"`
	AvatarURL   string `json:"avatar_url"`
	FacultyName string `json:"faculty_name,omitempty"`
	IsFollowing bool   `json:"is_following"`
	FollowsYou  bool   `json:"follows_you"`
}

type PaginatedFollowUsersResponse struct {
	Data []FollowUserResponse `json:"data"`
	Meta threaddto.FeedMeta   `json:"meta"`
}
