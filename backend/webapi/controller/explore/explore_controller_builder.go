package explorectrl

import (
	exploremodel "github.com/sunibgram/domain/model/explore"
	ctrlshared "github.com/sunibgram/webapi/controller/_shared"
	exploredto "github.com/sunibgram/webapi/dto/explore"
)

func (c *ExploreController) toPeopleResponses(users []exploremodel.ExploreUserResult) []exploredto.ExplorePeopleResponse {
	responses := make([]exploredto.ExplorePeopleResponse, len(users))
	for i, item := range users {
		avatarURL := ctrlshared.BuildMediaURL(item.AvatarObjectName, c.profileService.GetURL)

		responses[i] = exploredto.ExplorePeopleResponse{
			UserID:         item.UserID,
			UserProfilePic: avatarURL,
			Username:       item.Username,
			Name:           item.Name,
			Bio:            item.Bio,
			IsFollowing:    item.IsFollowing,
			FollowsYou:     item.FollowsYou,
			Faculty:        item.FacultyName,
			MutualCount:    item.MutualCount,
		}
	}
	return responses
}

func (c *ExploreController) toExploreCommunityResponses(communities []exploremodel.ExploreCommunityResult) []exploredto.ExploreCommunityResponse {
	responses := make([]exploredto.ExploreCommunityResponse, len(communities))
	for i, comm := range communities {
		responses[i] = exploredto.ExploreCommunityResponse{
			CommunityID:   comm.CommunityID,
			CommunityName: comm.Name,
			Description:   comm.Description,
			Category:      comm.CategoryName,
			IsPrivate:     comm.IsPrivate,
			MemberCount:   comm.MemberCount,
			IsJoin:        comm.IsJoin,
			IsPinned:      comm.IsPinned,
			IsRequested:   comm.IsRequested,
			BannerURL:     ctrlshared.BuildMediaURL(comm.BannerObjectName, c.communityService.GetURL),
		}
	}
	return responses
}
