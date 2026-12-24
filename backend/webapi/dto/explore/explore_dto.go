package exploredto

type ExplorePeopleResponse struct {
	UserID         uint   `json:"userId"`
	UserProfilePic string `json:"user_profile_pic"`
	Username       string `json:"username"`
	Name           string `json:"name"`
	Bio            string `json:"bio"`
	IsFollowing    bool   `json:"is_following"`
	FollowsYou     bool   `json:"follows_you"`
	Faculty        string `json:"faculty"`
	MutualCount    int    `json:"mutual_count"`
}

type ExploreCommunityResponse struct {
	CommunityID   uint   `json:"community_id"`
	CommunityName string `json:"community_name"`
	Description   string `json:"description"`
	Category      string `json:"category"`
	IsPrivate     bool   `json:"is_private"`
	MemberCount   int    `json:"member_count"`
	IsJoin        bool   `json:"is_join"`
	IsPinned      bool   `json:"is_pinned"`
	IsRequested   bool   `json:"is_requested"`
	BannerURL     string `json:"banner_url"`
}
