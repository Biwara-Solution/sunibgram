package threadpinctrl

import (
	"github.com/gofiber/fiber/v2"

	threadpinsvciface "github.com/sunibgram/domain/service/thread_pin"
	ctrlshared "github.com/sunibgram/webapi/controller/_shared"
)

type ThreadPinController struct {
	threadPinService threadpinsvciface.IThreadPinService
}

func NewThreadPinController(threadPinService threadpinsvciface.IThreadPinService) *ThreadPinController {
	return &ThreadPinController{threadPinService: threadPinService}
}

func (c *ThreadPinController) Pin(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}

	threadID, ok := ctrlshared.ParseIDParam(ctx, "id", "thread")
	if !ok {
		return nil
	}

	if err := c.threadPinService.Pin(claims.UserID, threadID); err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}

	return ctx.Status(fiber.StatusOK).JSON(fiber.Map{"message": "pinned successfully"})
}

func (c *ThreadPinController) Unpin(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}

	threadID, ok := ctrlshared.ParseIDParam(ctx, "id", "thread")
	if !ok {
		return nil
	}

	if err := c.threadPinService.Unpin(claims.UserID, threadID); err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}

	return ctx.Status(fiber.StatusOK).JSON(fiber.Map{"message": "unpinned successfully"})
}
