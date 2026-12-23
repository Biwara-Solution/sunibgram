package explorectrl

import (
	communitymodel "github.com/sunibgram/domain/model/community"
	exploremodel "github.com/sunibgram/domain/model/explore"
	ctrlshared "github.com/sunibgram/webapi/controller/_shared"
	dtoutils "github.com/sunibgram/webapi/dto/_shared"
	communitydto "github.com/sunibgram/webapi/dto/community"
	exploredto "github.com/sunibgram/webapi/dto/explore"
)

func (c *ExploreController) toResponse(result *exploremodel.ExploreResult) exploredto.ExploreResponse {
	return exploredto.ExploreResponse{
		Users:   c.toUserResponses(result.Users),
		Threads: c.toThreadResponses(result.Threads),
	}
}

func (c *ExploreController) toUserResponses(users []exploremodel.ExploreUserResult) []exploredto.ExploreUserResponse {
	responses := make([]exploredto.ExploreUserResponse, len(users))
	for i, item := range users {
		avatarURL := ctrlshared.BuildMediaURL(item.AvatarObjectName, c.profileService.GetURL)

		responses[i] = exploredto.ExploreUserResponse{
			UserID:      item.UserID,
			Profile:     avatarURL,
			Username:    item.Username,
			Name:        item.Name,
			IsFollowing: item.IsFollowing,
		}
	}
	return responses
}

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
			Faculty:        item.FacultyName,
			MutualCount:    item.MutualCount,
		}
	}
	return responses
}

func (c *ExploreController) toThreadResponses(threads []exploremodel.ExploreThreadResult) []exploredto.ExploreThreadResponse {
	responses := make([]exploredto.ExploreThreadResponse, len(threads))
	for i, thread := range threads {
		responses[i] = exploredto.ExploreThreadResponse{Content: thread.Content}
	}
	return responses
}

func (c *ExploreController) toCommunityResponses(communities []communitymodel.Community) []communitydto.CommunityResponse {
	responses := make([]communitydto.CommunityResponse, len(communities))
	for i := range communities {
		responses[i] = c.toCommunityResponse(&communities[i])
	}
	return responses
}

func (c *ExploreController) toExploreCommunityResponses(communities []exploremodel.ExploreCommunityResult) []exploredto.ExploreCommunityResponse {
	responses := make([]exploredto.ExploreCommunityResponse, len(communities))
	for i, comm := range communities {
		responses[i] = exploredto.ExploreCommunityResponse{
			CommunityID:   comm.CommunityID,
			CommunityName: comm.Name,
			MemberCount:   comm.MemberCount,
			IsJoin:        comm.IsJoin,
			BannerURL:     ctrlshared.BuildMediaURL(comm.BannerObjectName, c.communityService.GetURL),
		}
	}
	return responses
}

func (c *ExploreController) toCommunityResponse(comm *communitymodel.Community) communitydto.CommunityResponse {
	bannerURL := ctrlshared.BuildMediaURL(comm.BannerObjectName, c.communityService.GetURL)
	var categoryName string
	if comm.Category != nil {
		categoryName = comm.Category.Name
	}
	return communitydto.CommunityResponse{
		CommunityID:  comm.CommunityID,
		UserID:       comm.UserID,
		Username:     comm.User.UserName,
		Name:         comm.Name,
		Description:  comm.Description,
		Rules:        nil,
		CategoryName: categoryName,
		Visibility:   string(comm.Visibility),
		BannerURL:    bannerURL,
		MemberCount:  comm.MemberCount,
		CreatedAt:    dtoutils.Wrap(comm.CreatedAt),
		UpdatedAt:    dtoutils.Wrap(comm.UpdatedAt),
	}
}
