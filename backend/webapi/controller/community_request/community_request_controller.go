package communityrequestctrl

import (
	"github.com/gofiber/fiber/v2"

	communityrequestsvciface "github.com/sunibgram/domain/service/community_request"
	userprofilesvciface "github.com/sunibgram/domain/service/user_profile"
	ctrlshared "github.com/sunibgram/webapi/controller/_shared"
	utils "github.com/sunibgram/webapi/dto/_shared"
	communityrequestdto "github.com/sunibgram/webapi/dto/community_request"
)

type CommunityRequestController struct {
	requestService communityrequestsvciface.ICommunityRequestService
	profileService userprofilesvciface.IUserProfileService
}

func NewCommunityRequestController(requestService communityrequestsvciface.ICommunityRequestService, profileService userprofilesvciface.IUserProfileService) *CommunityRequestController {
	return &CommunityRequestController{requestService: requestService, profileService: profileService}
}

func (c *CommunityRequestController) Send(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}

	id, ok := ctrlshared.ParseIDParam(ctx, "id", "community")
	if !ok {
		return nil
	}

	if err := c.requestService.Send(ctx.UserContext(), id, claims.UserID); err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}

	return ctx.Status(fiber.StatusOK).JSON(fiber.Map{"message": "join request sent"})
}

func (c *CommunityRequestController) Cancel(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}

	id, ok := ctrlshared.ParseIDParam(ctx, "id", "community")
	if !ok {
		return nil
	}

	if err := c.requestService.Cancel(ctx.UserContext(), id, claims.UserID); err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}

	return ctx.Status(fiber.StatusOK).JSON(fiber.Map{"message": "join request cancelled"})
}

func (c *CommunityRequestController) Approve(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}

	id, ok := ctrlshared.ParseIDParam(ctx, "id", "community")
	if !ok {
		return nil
	}

	targetID, ok := ctrlshared.ParseIDParam(ctx, "userId", "user")
	if !ok {
		return nil
	}

	if err := c.requestService.Approve(ctx.UserContext(), id, claims.UserID, targetID); err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}

	return ctx.Status(fiber.StatusOK).JSON(fiber.Map{"message": "request approved"})
}

func (c *CommunityRequestController) Decline(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}

	id, ok := ctrlshared.ParseIDParam(ctx, "id", "community")
	if !ok {
		return nil
	}

	targetID, ok := ctrlshared.ParseIDParam(ctx, "userId", "user")
	if !ok {
		return nil
	}

	if err := c.requestService.Decline(ctx.UserContext(), id, claims.UserID, targetID); err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}

	return ctx.Status(fiber.StatusOK).JSON(fiber.Map{"message": "request declined"})
}

func (c *CommunityRequestController) GetPending(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}

	id, ok := ctrlshared.ParseIDParam(ctx, "id", "community")
	if !ok {
		return nil
	}

	requests, err := c.requestService.GetPending(ctx.UserContext(), id, claims.UserID)
	if err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}
	data := make([]communityrequestdto.CommunityRequestResponse, len(requests))
	for i, r := range requests {
		data[i] = communityrequestdto.CommunityRequestResponse{
			UserID:    r.UserID,
			Name:      r.Name,
			Username:  r.Username,
			AvatarURL: ctrlshared.BuildMediaURL(r.AvatarObjectName, c.profileService.GetURL),
			Faculty:   r.FacultyName,
			CreatedAt: utils.Wrap(r.CreatedAt),
		}
	}
	return ctx.JSON(fiber.Map{"data": data})
}
