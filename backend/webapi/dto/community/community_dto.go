package communitydto

import communityruledto "github.com/sunibgram/webapi/dto/community_rule"

type CommunityResponse struct {
	CommunityID  uint                                         `json:"community_id"`
	Name         string                                       `json:"name"`
	Description  string                                       `json:"description"`
	Rules        []communityruledto.CommunityRuleMiniResponse `json:"rules"`
	CategoryID   string                                       `json:"category_id"`
	CategoryName string                                       `json:"category_name"`
	Visibility   string                                       `json:"visibility"`
	BannerURL    string                                       `json:"banner_url"`
	MemberCount  int                                          `json:"member_count"`
	// Role is ADMIN or MEMBER, and empty when the viewer is not a member.
	Role        string `json:"role"`
	IsRequested bool   `json:"is_requested"`
	// IsBanned is true when an admin banned the viewer.
	IsBanned bool `json:"is_banned"`
}
