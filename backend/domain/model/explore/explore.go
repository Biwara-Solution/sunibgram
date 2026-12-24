package exploremodel

import "github.com/google/uuid"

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

// CommunityMembership narrows a list of communities to those the viewer is in, or is not in.
type CommunityMembership string

const (
	CommunitiesJoined    CommunityMembership = "joined"
	CommunitiesNotJoined CommunityMembership = "not_joined"
)

// CommunityFilter says which communities a list shows. An empty field does not filter.
type CommunityFilter struct {
	Query      string
	CategoryID *uuid.UUID
	Membership CommunityMembership
}

type ExploreCommunityResult struct {
	CommunityID      uint
	Name             string
	Description      string
	CategoryName     string
	IsPrivate        bool
	MemberCount      int
	IsJoin           bool
	IsPinned         bool
	IsRequested      bool
	BannerObjectName string
}
