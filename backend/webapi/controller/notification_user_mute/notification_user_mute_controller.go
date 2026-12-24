package notificationusermutectrl

import (
	"github.com/gofiber/fiber/v2"

	notificationusermutesvciface "github.com/sunibgram/domain/service/notification_user_mute"
	userprofilesvciface "github.com/sunibgram/domain/service/user_profile"
	ctrlshared "github.com/sunibgram/webapi/controller/_shared"
)

type NotificationUserMuteController struct {
	muteService    notificationusermutesvciface.INotificationUserMuteService
	profileService userprofilesvciface.IUserProfileService
}

func NewNotificationUserMuteController(muteService notificationusermutesvciface.INotificationUserMuteService, profileService userprofilesvciface.IUserProfileService) *NotificationUserMuteController {
	return &NotificationUserMuteController{muteService: muteService, profileService: profileService}
}

func (c *NotificationUserMuteController) Mute(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}
	targetID, ok := ctrlshared.ParseIDParam(ctx, "id", "user")
	if !ok {
		return nil
	}
	if err := c.muteService.Mute(claims.UserID, targetID); err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}
	return ctx.Status(fiber.StatusOK).JSON(fiber.Map{"message": "muted successfully"})
}

func (c *NotificationUserMuteController) Unmute(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}
	targetID, ok := ctrlshared.ParseIDParam(ctx, "id", "user")
	if !ok {
		return nil
	}
	if err := c.muteService.Unmute(claims.UserID, targetID); err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}
	return ctx.Status(fiber.StatusOK).JSON(fiber.Map{"message": "unmuted successfully"})
}

func (c *NotificationUserMuteController) GetMyMutedUsers(ctx *fiber.Ctx) error {
	return ctrlshared.SendMyPeople(ctx, c.profileService, c.muteService.GetMutedUsers)
}
