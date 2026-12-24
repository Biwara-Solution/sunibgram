package exploresvciface

import (
	"context"

	exploremodel "github.com/sunibgram/domain/model/explore"
	threadmodel "github.com/sunibgram/domain/model/thread"
)

type IExploreService interface {
	GetPosts(ctx context.Context, viewerID uint, filter threadmodel.ListFilter, cursor string, limit int) (*threadmodel.Page, error)
	GetPeople(ctx context.Context, query string, requesterID uint, page, limit int) ([]exploremodel.ExploreUserResult, error)
	GetCommunities(ctx context.Context, filter exploremodel.CommunityFilter, requesterID uint, page, limit int) ([]exploremodel.ExploreCommunityResult, error)
	GetFacultySuggestions(ctx context.Context, requesterID uint, page, limit int) ([]exploremodel.ExploreUserResult, error)
	GetMutualSuggestions(ctx context.Context, requesterID uint, page, limit int) ([]exploremodel.ExploreUserResult, error)
	GetSuggestedPeoplePreview(ctx context.Context, requesterID uint) ([]exploremodel.ExploreUserResult, error)
	GetSuggestedPeople(ctx context.Context, requesterID uint, limit int) ([]exploremodel.ExploreUserResult, error)
	GetOnboardingPeople(ctx context.Context, requesterID uint, q string, limit int) ([]exploremodel.ExploreUserResult, error)
}
