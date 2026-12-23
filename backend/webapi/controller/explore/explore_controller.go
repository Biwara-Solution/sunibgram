package explorectrl

import (
	"github.com/gofiber/fiber/v2"

	threadmodel "github.com/sunibgram/domain/model/thread"
	communitysvciface "github.com/sunibgram/domain/service/community"
	exploresvciface "github.com/sunibgram/domain/service/explore"
	userprofilesvciface "github.com/sunibgram/domain/service/user_profile"
	ctrlshared "github.com/sunibgram/webapi/controller/_shared"
	authdto "github.com/sunibgram/webapi/dto/auth"
	webapiutils "github.com/sunibgram/webapi/utils"
)

type ExploreController struct {
	exploreService   exploresvciface.IExploreService
	profileService   userprofilesvciface.IUserProfileService
	communityService communitysvciface.ICommunityService
	posts            ctrlshared.Posts
}

func NewExploreController(exploreService exploresvciface.IExploreService, profileService userprofilesvciface.IUserProfileService, communityService communitysvciface.ICommunityService, posts ctrlshared.Posts) *ExploreController {
	return &ExploreController{exploreService: exploreService, profileService: profileService, communityService: communityService, posts: posts}
}

func (c *ExploreController) ExploreSearch(ctx *fiber.Ctx) error {
	claims, ok := webapiutils.Get(ctx)
	var requesterID *uint
	if ok {
		requesterID = &claims.UserID
	}
	page, limit := ctrlshared.ParsePagination(ctx)

	result, err := c.exploreService.ExploreSearch(ctx.Context(), ctx.Query("q"), requesterID, page, limit)
	if err != nil {
		if err.Error() == "query is required" {
			return ctrlshared.HandleServiceError(ctx, err)
		}
		return ctx.Status(fiber.StatusInternalServerError).JSON(authdto.ErrorResponse{Message: "internal server error"})
	}
	return ctx.Status(fiber.StatusOK).JSON(c.toResponse(result))
}

func (c *ExploreController) GetTop(ctx *fiber.Ctx) error {
	return c.sendPosts(ctx, threadmodel.ListTop)
}

func (c *ExploreController) GetLatest(ctx *fiber.Ctx) error {
	return c.sendPosts(ctx, threadmodel.ListRecent)
}

func (c *ExploreController) sendPosts(ctx *fiber.Ctx, sort threadmodel.ListSort) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}
	cursor, limit := ctrlshared.ParseCursor(ctx)
	page, err := c.exploreService.GetPosts(ctx.Context(), claims.UserID, ctx.Query("q"), false, sort, cursor, limit)
	return c.posts.SendPage(ctx, claims.UserID, page, err)
}

func (c *ExploreController) GetPeople(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}
	page, limit := ctrlshared.ParsePagination(ctx)

	users, err := c.exploreService.GetPeople(ctx.Context(), ctx.Query("q"), claims.UserID, page, limit)
	if err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}
	return ctx.Status(fiber.StatusOK).JSON(fiber.Map{"data": c.toPeopleResponses(users)})
}

func (c *ExploreController) GetMedia(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}
	cursor, limit := ctrlshared.ParseCursor(ctx)
	page, err := c.exploreService.GetPosts(ctx.Context(), claims.UserID, ctx.Query("q"), true, threadmodel.ListRecent, cursor, limit)
	return c.posts.SendMediaPage(ctx, page, err)
}

func (c *ExploreController) GetCommunities(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}
	page, limit := ctrlshared.ParsePagination(ctx)

	communities, _, err := c.exploreService.GetCommunities(ctx.Context(), ctx.Query("q"), claims.UserID, page, limit)
	if err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}
	return ctx.Status(fiber.StatusOK).JSON(fiber.Map{"data": c.toExploreCommunityResponses(communities)})
}

// GetFacultySuggestions returns people who share a faculty with the requester.
func (c *ExploreController) GetFacultySuggestions(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}

	page, limit := ctrlshared.ParsePagination(ctx)

	users, err := c.exploreService.GetFacultySuggestions(ctx.Context(), claims.UserID, page, limit)
	if err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}
	return ctx.Status(fiber.StatusOK).JSON(fiber.Map{"data": c.toPeopleResponses(users)})
}

// GetMutualSuggestions returns mutual-following (friends-of-friends) candidates.
func (c *ExploreController) GetMutualSuggestions(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}

	page, limit := ctrlshared.ParsePagination(ctx)

	users, err := c.exploreService.GetMutualSuggestions(ctx.Context(), claims.UserID, page, limit)
	if err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}
	return ctx.Status(fiber.StatusOK).JSON(fiber.Map{"data": c.toPeopleResponses(users)})
}

// GetOnboardingSuggestions backs the first-time follow gate: no `q` → ranked
// suggestions, `q` → people search; either way ≤10, self- and admin-excluded.
func (c *ExploreController) GetOnboardingSuggestions(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}

	limit := ctx.QueryInt("limit", 10)

	users, err := c.exploreService.GetOnboardingPeople(ctx.Context(), claims.UserID, ctx.Query("q"), limit)
	if err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}
	return ctx.Status(fiber.StatusOK).JSON(fiber.Map{"data": c.toPeopleResponses(users)})
}

// GetSuggestedPeople returns up to `limit` people (mutual → faculty → random),
// used by the onboarding follow gate. Defaults/caps limit in the service.
func (c *ExploreController) GetSuggestedPeople(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}

	limit := ctx.QueryInt("limit", 10)

	users, err := c.exploreService.GetSuggestedPeople(ctx.Context(), claims.UserID, limit)
	if err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}
	return ctx.Status(fiber.StatusOK).JSON(fiber.Map{"data": c.toPeopleResponses(users)})
}

// GetSuggestedPeoplePreview returns up to 3 people (mutual → faculty → random).
func (c *ExploreController) GetSuggestedPeoplePreview(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}

	users, err := c.exploreService.GetSuggestedPeoplePreview(ctx.Context(), claims.UserID)
	if err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}
	return ctx.Status(fiber.StatusOK).JSON(fiber.Map{"data": c.toPeopleResponses(users)})
}
