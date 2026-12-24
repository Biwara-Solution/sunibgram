package userblockctrl

import (
	"github.com/gofiber/fiber/v2"

	userblocksvciface "github.com/sunibgram/domain/service/user_block"
	userprofilesvciface "github.com/sunibgram/domain/service/user_profile"
	ctrlshared "github.com/sunibgram/webapi/controller/_shared"
)

type UserBlockController struct {
	blockService   userblocksvciface.IUserBlockService
	profileService userprofilesvciface.IUserProfileService
}

func NewUserBlockController(blockService userblocksvciface.IUserBlockService, profileService userprofilesvciface.IUserProfileService) *UserBlockController {
	return &UserBlockController{blockService: blockService, profileService: profileService}
}

func (c *UserBlockController) Block(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}
	targetID, ok := ctrlshared.ParseIDParam(ctx, "id", "user")
	if !ok {
		return nil
	}
	if err := c.blockService.Block(claims.UserID, targetID); err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}
	return ctx.Status(fiber.StatusOK).JSON(fiber.Map{"message": "blocked successfully"})
}

func (c *UserBlockController) Unblock(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}
	targetID, ok := ctrlshared.ParseIDParam(ctx, "id", "user")
	if !ok {
		return nil
	}
	if err := c.blockService.Unblock(claims.UserID, targetID); err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}
	return ctx.Status(fiber.StatusOK).JSON(fiber.Map{"message": "unblocked successfully"})
}

func (c *UserBlockController) GetMyBlockedUsers(ctx *fiber.Ctx) error {
	return ctrlshared.SendMyPeople(ctx, c.profileService, c.blockService.GetBlockedUsers)
}
