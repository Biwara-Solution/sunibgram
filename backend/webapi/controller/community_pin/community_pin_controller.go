package communitypinctrl

import (
	"github.com/gofiber/fiber/v2"

	communitypinsvciface "github.com/sunibgram/domain/service/community_pin"
	ctrlshared "github.com/sunibgram/webapi/controller/_shared"
	authdto "github.com/sunibgram/webapi/dto/auth"
)

type CommunityPinController struct {
	pinService communitypinsvciface.ICommunityPinService
}

func NewCommunityPinController(pinService communitypinsvciface.ICommunityPinService) *CommunityPinController {
	return &CommunityPinController{pinService: pinService}
}

func (c *CommunityPinController) Pin(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}
	communityID, ok := ctrlshared.ParseIDParam(ctx, "id", "community")
	if !ok {
		return nil
	}
	if err := c.pinService.Pin(claims.UserID, communityID); err != nil {
		return communityPinErrorResponse(ctx, err)
	}
	return ctx.Status(fiber.StatusOK).JSON(fiber.Map{"message": "community pinned successfully"})
}

func (c *CommunityPinController) Unpin(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}
	communityID, ok := ctrlshared.ParseIDParam(ctx, "id", "community")
	if !ok {
		return nil
	}
	if err := c.pinService.Unpin(claims.UserID, communityID); err != nil {
		return communityPinErrorResponse(ctx, err)
	}
	return ctx.Status(fiber.StatusOK).JSON(fiber.Map{"message": "community unpinned successfully"})
}

func communityPinErrorResponse(ctx *fiber.Ctx, err error) error {
	switch err.Error() {
	case "community not found":
		return ctx.Status(fiber.StatusNotFound).JSON(authdto.ErrorResponse{Message: err.Error()})
	default:
		return ctrlshared.HandleServiceError(ctx, err)
	}
}
