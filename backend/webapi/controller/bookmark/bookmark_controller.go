package bookmarkctrl

import (
	"github.com/gofiber/fiber/v2"

	bookmarksvciface "github.com/sunibgram/domain/service/bookmark"
	ctrlshared "github.com/sunibgram/webapi/controller/_shared"
)

type BookmarkController struct {
	bookmarkService bookmarksvciface.IBookmarkService
	posts           ctrlshared.Posts
}

func NewBookmarkController(bookmarkService bookmarksvciface.IBookmarkService, posts ctrlshared.Posts) *BookmarkController {
	return &BookmarkController{bookmarkService: bookmarkService, posts: posts}
}

func (c *BookmarkController) Bookmark(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}

	threadID, ok := ctrlshared.ParseIDParam(ctx, "id", "thread")
	if !ok {
		return nil
	}

	bookmarkID, err := c.bookmarkService.Bookmark(claims.UserID, threadID)
	if err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}

	return ctx.Status(fiber.StatusOK).JSON(fiber.Map{
		"message":     "bookmarked successfully",
		"bookmark_id": bookmarkID,
	})
}

func (c *BookmarkController) Unbookmark(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}

	threadID, ok := ctrlshared.ParseIDParam(ctx, "id", "thread")
	if !ok {
		return nil
	}

	if err := c.bookmarkService.Unbookmark(claims.UserID, threadID); err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}

	return ctx.Status(fiber.StatusOK).JSON(fiber.Map{"message": "unbookmarked successfully"})
}

func (c *BookmarkController) GetMyBookmarks(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}

	cursor, limit := ctrlshared.ParseCursor(ctx)
	page, err := c.bookmarkService.GetMyBookmarks(ctx.UserContext(), claims.UserID, cursor, limit)
	return c.posts.SendPage(ctx, claims.UserID, page, err)
}
