package communitymemberdto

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
