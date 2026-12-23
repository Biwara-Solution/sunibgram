package exploredto

type ExploreResponse struct {
	Threads []ExploreThreadResponse `json:"threads"`
	Users   []ExploreUserResponse   `json:"users"`
}

type ExploreUserResponse struct {
	UserID      uint   `json:"userId"`
	Profile     string `json:"profile"`
	Username    string `json:"username"`
	Name        string `json:"name"`
	IsFollowing bool   `json:"is_following"`
}

type ExplorePeopleResponse struct {
	UserID         uint   `json:"userId"`
	UserProfilePic string `json:"user_profile_pic"`
	Username       string `json:"username"`
	Name           string `json:"name"`
	Bio            string `json:"bio"`
	IsFollowing    bool   `json:"is_following"`
	Faculty        string `json:"faculty"`
	MutualCount    int    `json:"mutual_count"`
}

type ExploreThreadResponse struct {
	Content string `json:"content"`
}

type ExploreCommunityResponse struct {
	CommunityID   uint   `json:"community_id"`
	CommunityName string `json:"community_name"`
	MemberCount   int    `json:"member_count"`
	IsJoin        bool   `json:"is_join"`
	BannerURL     string `json:"banner_url"`
}
