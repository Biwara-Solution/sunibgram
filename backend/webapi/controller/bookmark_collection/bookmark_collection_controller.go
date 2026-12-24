package bookmarkcollectionctrl

import (
	"github.com/gofiber/fiber/v2"

	bookmarkcollectionsvciface "github.com/sunibgram/domain/service/bookmark_collection"
	ctrlshared "github.com/sunibgram/webapi/controller/_shared"
	authdto "github.com/sunibgram/webapi/dto/auth"
	bookmarkcollectiondto "github.com/sunibgram/webapi/dto/bookmark_collection"
)

type BookmarkCollectionController struct {
	svc   bookmarkcollectionsvciface.IBookmarkCollectionService
	posts ctrlshared.Posts
}

func NewBookmarkCollectionController(svc bookmarkcollectionsvciface.IBookmarkCollectionService, posts ctrlshared.Posts) *BookmarkCollectionController {
	return &BookmarkCollectionController{svc: svc, posts: posts}
}

func (c *BookmarkCollectionController) Create(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}
	var req bookmarkcollectiondto.CreateCollectionRequest
	if err := ctx.BodyParser(&req); err != nil {
		return ctx.Status(fiber.StatusBadRequest).JSON(authdto.ErrorResponse{Message: "invalid request body"})
	}
	collection, err := c.svc.Create(claims.UserID, req.Name, req.Description)
	if err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}
	return ctx.Status(fiber.StatusCreated).JSON(fiber.Map{"collection_id": collection.ID})
}

func (c *BookmarkCollectionController) List(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}
	collections, saved, err := c.svc.ListMine(claims.UserID, uint(max(ctx.QueryInt("post_id"), 0)))
	if err != nil {
		return ctx.Status(fiber.StatusInternalServerError).JSON(authdto.ErrorResponse{Message: "internal server error"})
	}
	data := make([]bookmarkcollectiondto.CollectionResponse, len(collections))
	for i := range collections {
		data[i] = bookmarkcollectiondto.ToCollectionResponse(&collections[i])
	}
	return ctx.Status(fiber.StatusOK).JSON(bookmarkcollectiondto.CollectionListResponse{Data: data, SavedCount: saved})
}

func (c *BookmarkCollectionController) Get(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}
	collectionID, ok := ctrlshared.ParseIDParam(ctx, "id", "collection")
	if !ok {
		return nil
	}
	collection, err := c.svc.GetMine(claims.UserID, collectionID)
	if err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}
	return ctx.Status(fiber.StatusOK).JSON(bookmarkcollectiondto.ToCollectionResponse(collection))
}

func (c *BookmarkCollectionController) Update(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}
	collectionID, ok := ctrlshared.ParseIDParam(ctx, "id", "collection")
	if !ok {
		return nil
	}
	var req bookmarkcollectiondto.UpdateCollectionRequest
	if err := ctx.BodyParser(&req); err != nil {
		return ctx.Status(fiber.StatusBadRequest).JSON(authdto.ErrorResponse{Message: "invalid request body"})
	}
	if err := c.svc.Update(claims.UserID, collectionID, req.Name, req.Description); err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}
	return ctx.Status(fiber.StatusOK).JSON(fiber.Map{"message": "collection updated successfully"})
}

func (c *BookmarkCollectionController) Delete(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}
	collectionID, ok := ctrlshared.ParseIDParam(ctx, "id", "collection")
	if !ok {
		return nil
	}
	if err := c.svc.Delete(claims.UserID, collectionID); err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}
	return ctx.Status(fiber.StatusOK).JSON(fiber.Map{"message": "collection deleted successfully"})
}

func (c *BookmarkCollectionController) AddThread(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}
	collectionID, ok := ctrlshared.ParseIDParam(ctx, "id", "collection")
	if !ok {
		return nil
	}
	var req bookmarkcollectiondto.AddThreadRequest
	if err := ctx.BodyParser(&req); err != nil {
		return ctx.Status(fiber.StatusBadRequest).JSON(authdto.ErrorResponse{Message: "invalid request body"})
	}
	if req.ThreadID == 0 {
		return ctx.Status(fiber.StatusBadRequest).JSON(authdto.ErrorResponse{Message: "thread_id is required"})
	}
	if err := c.svc.AddThread(claims.UserID, collectionID, req.ThreadID); err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}
	return ctx.Status(fiber.StatusOK).JSON(fiber.Map{"message": "thread added to collection successfully"})
}

func (c *BookmarkCollectionController) RemoveThread(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}
	collectionID, ok := ctrlshared.ParseIDParam(ctx, "id", "collection")
	if !ok {
		return nil
	}
	threadID, ok := ctrlshared.ParseIDParam(ctx, "threadId", "thread")
	if !ok {
		return nil
	}
	if err := c.svc.RemoveThread(claims.UserID, collectionID, threadID); err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}
	return ctx.Status(fiber.StatusOK).JSON(fiber.Map{"message": "thread removed from collection successfully"})
}

func (c *BookmarkCollectionController) ListThreads(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}
	collectionID, ok := ctrlshared.ParseIDParam(ctx, "id", "collection")
	if !ok {
		return nil
	}
	cursor, limit := ctrlshared.ParseCursor(ctx)
	page, err := c.svc.ListThreads(ctx.UserContext(), claims.UserID, collectionID, cursor, limit)
	return c.posts.SendPage(ctx, claims.UserID, page, err)
}
