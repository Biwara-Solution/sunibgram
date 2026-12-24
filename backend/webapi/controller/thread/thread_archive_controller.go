package threadctrl

import (
	"github.com/gofiber/fiber/v2"

	ctrlshared "github.com/sunibgram/webapi/controller/_shared"
	threaddto "github.com/sunibgram/webapi/dto/thread"
)

func (c *ThreadController) GetArchive(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}
	cursor, limit := ctrlshared.ParseCursor(ctx)
	page, err := c.threadService.Archived(ctx.UserContext(), claims.UserID, ctx.Query("q"), cursor, limit)
	return c.posts.SendPage(ctx, claims.UserID, page, err)
}

func (c *ThreadController) Archive(ctx *fiber.Ctx) error {
	return c.setArchived(ctx, c.threadService.Archive)
}

func (c *ThreadController) Restore(ctx *fiber.Ctx) error {
	return c.setArchived(ctx, c.threadService.Restore)
}

func (c *ThreadController) setArchived(ctx *fiber.Ctx, set func(id, userID uint) error) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}
	id, ok := ctrlshared.ParseIDParam(ctx, "id", "thread")
	if !ok {
		return nil
	}
	if err := set(id, claims.UserID); err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}
	return ctx.SendStatus(fiber.StatusNoContent)
}

// CountOld says how many posts would leave if posts older than ?days= were archived now.
func (c *ThreadController) CountOld(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}
	count, err := c.threadService.CountOld(ctx.UserContext(), claims.UserID, ctx.QueryInt("days"))
	if err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}
	return ctx.JSON(fiber.Map{"count": count})
}

func (c *ThreadController) ArchiveAfter(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}
	var req threaddto.ArchiveAfterRequest
	if err := ctx.BodyParser(&req); err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}
	if err := c.threadService.ArchiveAfter(ctx.UserContext(), claims.UserID, req.Days); err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}
	return ctx.SendStatus(fiber.StatusNoContent)
}
