package exploremodel

type ExploreUserResult struct {
	UserID           uint
	Name             string
	Username         string
	Bio              string
	AvatarObjectName string
	IsFollowing      bool
	FollowsYou       bool
	FacultyName      string
	// MutualCount is how many people the viewer follows who follow this person.
	MutualCount int
}

type ExploreCommunityResult struct {
	CommunityID      uint
	Name             string
	Description      string
	CategoryName     string
	IsPrivate        bool
	MemberCount      int
	IsJoin           bool
	IsRequested      bool
	BannerObjectName string
}
