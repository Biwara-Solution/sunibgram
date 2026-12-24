package explorerepoiface

import (
	"context"

	exploremodel "github.com/sunibgram/domain/model/explore"
)

type IExploreRepository interface {
	FindPeople(ctx context.Context, query string, requesterID uint, page, limit int) ([]exploremodel.ExploreUserResult, error)
	FindCommunities(ctx context.Context, filter exploremodel.CommunityFilter, requesterID uint, page, limit int) ([]exploremodel.ExploreCommunityResult, error)
	FindFacultySuggestions(ctx context.Context, requesterID uint, page, limit int) ([]exploremodel.ExploreUserResult, error)
	FindMutualSuggestions(ctx context.Context, requesterID uint, page, limit int) ([]exploremodel.ExploreUserResult, error)
	FindRandomSuggestions(ctx context.Context, requesterID uint, page, limit int) ([]exploremodel.ExploreUserResult, error)
}
