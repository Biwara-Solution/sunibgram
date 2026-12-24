package likectrl

import (
	"github.com/gofiber/fiber/v2"

	likesvciface "github.com/sunibgram/domain/service/like"
	ctrlshared "github.com/sunibgram/webapi/controller/_shared"
)

type LikeController struct {
	likeService likesvciface.ILikeService
	posts       ctrlshared.Posts
}

func NewLikeController(likeService likesvciface.ILikeService, posts ctrlshared.Posts) *LikeController {
	return &LikeController{likeService: likeService, posts: posts}
}

func (c *LikeController) Like(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}

	threadID, ok := ctrlshared.ParseIDParam(ctx, "id", "thread")
	if !ok {
		return nil
	}

	if err := c.likeService.Like(claims.UserID, threadID); err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}

	return ctx.Status(fiber.StatusOK).JSON(fiber.Map{"message": "liked successfully"})
}

func (c *LikeController) Unlike(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}

	threadID, ok := ctrlshared.ParseIDParam(ctx, "id", "thread")
	if !ok {
		return nil
	}

	if err := c.likeService.Unlike(claims.UserID, threadID); err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}

	return ctx.Status(fiber.StatusOK).JSON(fiber.Map{"message": "unliked successfully"})
}

func (c *LikeController) GetMyLikes(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}

	cursor, limit := ctrlshared.ParseCursor(ctx)
	page, err := c.likeService.GetMyLikes(ctx.UserContext(), claims.UserID, cursor, limit)
	return c.posts.SendPage(ctx, claims.UserID, page, err)
}
