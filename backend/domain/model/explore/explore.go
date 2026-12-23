package exploremodel

type ExploreUserResult struct {
	UserID           uint
	Name             string
	Username         string
	Bio              string
	AvatarObjectName string
	IsFollowing      bool
	FacultyName      string
	// MutualCount is how many people the viewer follows who follow this person. Only suggestions fill it.
	MutualCount int
}

type ExploreThreadResult struct {
	UserID  uint
	Content string
}

type ExploreCommunityResult struct {
	CommunityID      uint
	Name             string
	MemberCount      int
	IsJoin           bool
	BannerObjectName string
}

type ExploreResult struct {
	Users   []ExploreUserResult
	Threads []ExploreThreadResult
}
