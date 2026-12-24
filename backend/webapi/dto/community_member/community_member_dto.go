package communitymemberdto

import utils "github.com/sunibgram/webapi/dto/_shared"

type CommunityPersonResponse struct {
	UserID      uint   `json:"user_id"`
	Username    string `json:"username"`
	Name        string `json:"name"`
	AvatarURL   string `json:"avatar_url"`
	Faculty     string `json:"faculty"`
	Role        string `json:"role"`
	IsFollowing bool   `json:"is_following"`
	// CanManage is true when the viewer may remove this person or change their role.
	CanManage bool `json:"can_manage"`
}

type BannedPersonResponse struct {
	UserID    uint                `json:"user_id"`
	Username  string              `json:"username"`
	AvatarURL string              `json:"avatar_url"`
	Faculty   string              `json:"faculty"`
	Reason    string              `json:"reason"`
	CreatedAt utils.FormattedTime `json:"created_at"`
	// BannedBy is 0 when that admin deleted their account.
	BannedBy   uint   `json:"banned_by"`
	BannedName string `json:"banned_name"`
}
