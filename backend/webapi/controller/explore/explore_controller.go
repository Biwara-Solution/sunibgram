package explorectrl

import (
	"github.com/gofiber/fiber/v2"
	"github.com/google/uuid"

	exploremodel "github.com/sunibgram/domain/model/explore"
	threadmodel "github.com/sunibgram/domain/model/thread"
	communitysvciface "github.com/sunibgram/domain/service/community"
	exploresvciface "github.com/sunibgram/domain/service/explore"
	userprofilesvciface "github.com/sunibgram/domain/service/user_profile"
	ctrlshared "github.com/sunibgram/webapi/controller/_shared"
	authdto "github.com/sunibgram/webapi/dto/auth"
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
	page, err := c.exploreService.GetPosts(ctx.UserContext(), claims.UserID, threadmodel.ListFilter{
		Query:     ctx.Query("q"),
		FacultyID: uint(max(ctx.QueryInt("faculty"), 0)),
		Days:      ctx.QueryInt("days"),
		Author:    ctx.Query("from"),
		Sort:      sort,
	}, cursor, limit)
	return c.posts.SendPage(ctx, claims.UserID, page, err)
}

func (c *ExploreController) GetPeople(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}
	page, limit := ctrlshared.ParsePageCursor(ctx)
	users, err := c.exploreService.GetPeople(ctx.UserContext(), ctx.Query("q"), claims.UserID, page, limit)
	if err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}
	return ctx.JSON(fiber.Map{"data": c.toPeopleResponses(users), "meta": ctrlshared.NextPage(page, limit, len(users))})
}

// GetCommunities lists communities. Every part of the query is optional: q, category and membership
// (joined or not_joined).
func (c *ExploreController) GetCommunities(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}
	page, limit := ctrlshared.ParsePageCursor(ctx)
	filter := exploremodel.CommunityFilter{Query: ctx.Query("q"), Membership: exploremodel.CommunityMembership(ctx.Query("membership"))}
	if raw := ctx.Query("category"); raw != "" {
		id, err := uuid.Parse(raw)
		if err != nil {
			return ctx.Status(fiber.StatusBadRequest).JSON(authdto.ErrorResponse{Message: "invalid category id"})
		}
		filter.CategoryID = &id
	}
	communities, err := c.exploreService.GetCommunities(ctx.UserContext(), filter, claims.UserID, page, limit)
	if err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}
	return ctx.JSON(fiber.Map{"data": c.toExploreCommunityResponses(communities), "meta": ctrlshared.NextPage(page, limit, len(communities))})
}

// GetFacultySuggestions returns people who share a faculty with the requester.
func (c *ExploreController) GetFacultySuggestions(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}

	page, limit := ctrlshared.ParsePagination(ctx)

	users, err := c.exploreService.GetFacultySuggestions(ctx.UserContext(), claims.UserID, page, limit)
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

	users, err := c.exploreService.GetMutualSuggestions(ctx.UserContext(), claims.UserID, page, limit)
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

	users, err := c.exploreService.GetOnboardingPeople(ctx.UserContext(), claims.UserID, ctx.Query("q"), limit)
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

	users, err := c.exploreService.GetSuggestedPeople(ctx.UserContext(), claims.UserID, limit)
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

	users, err := c.exploreService.GetSuggestedPeoplePreview(ctx.UserContext(), claims.UserID)
	if err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}
	return ctx.Status(fiber.StatusOK).JSON(fiber.Map{"data": c.toPeopleResponses(users)})
}
