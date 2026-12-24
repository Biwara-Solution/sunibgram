package communityrequestdto

import utils "github.com/sunibgram/webapi/dto/_shared"

type CommunityRequestResponse struct {
	UserID    uint                `json:"user_id"`
	Name      string              `json:"name"`
	Username  string              `json:"username"`
	AvatarURL string              `json:"avatar_url"`
	Faculty   string              `json:"faculty"`
	CreatedAt utils.FormattedTime `json:"created_at"`
}
