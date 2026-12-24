package notificationctrl

import (
	"time"

	"github.com/gofiber/fiber/v2"

	notificationsvciface "github.com/sunibgram/domain/service/notification"
	ctrlshared "github.com/sunibgram/webapi/controller/_shared"
	notificationdto "github.com/sunibgram/webapi/dto/notification"
)

type NotificationController struct {
	notificationService notificationsvciface.INotificationService
}

func NewNotificationController(notificationService notificationsvciface.INotificationService) *NotificationController {
	return &NotificationController{notificationService: notificationService}
}

func (c *NotificationController) GetMine(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}
	cursor, limit := ctrlshared.ParseCursor(ctx)
	var newSince time.Time
	if micros := ctx.QueryInt("new_since"); micros != 0 {
		newSince = time.UnixMicro(int64(micros))
	}
	page, err := c.notificationService.List(ctx.UserContext(), claims.UserID, ctx.Query("filter"), cursor, newSince, limit)
	if err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}
	return ctx.JSON(notificationdto.ToListResponse(page))
}

func (c *NotificationController) CountNew(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}
	count, err := c.notificationService.CountNew(ctx.UserContext(), claims.UserID)
	if err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}
	return ctx.JSON(notificationdto.CountResponse{Count: count})
}

func (c *NotificationController) MarkRead(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}
	if err := c.notificationService.MarkRead(ctx.UserContext(), claims.UserID); err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}
	return ctx.JSON(fiber.Map{"message": "activity marked as read"})
}

func (c *NotificationController) Delete(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}
	id, ok := ctrlshared.ParseIDParam(ctx, "id", "notification")
	if !ok {
		return nil
	}
	if err := c.notificationService.Delete(id, claims.UserID); err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}
	return ctx.JSON(fiber.Map{"message": "notification deleted successfully"})
}
