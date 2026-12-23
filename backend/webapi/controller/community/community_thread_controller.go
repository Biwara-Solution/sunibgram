package communityctrl

import (
	"github.com/gofiber/fiber/v2"
	"github.com/google/uuid"

	threadmodel "github.com/sunibgram/domain/model/thread"
	threadmediamodel "github.com/sunibgram/domain/model/thread_media"
	communitythreadpinsvciface "github.com/sunibgram/domain/service/community_thread_pin"
	threadsvciface "github.com/sunibgram/domain/service/thread"
	threadmediasvciface "github.com/sunibgram/domain/service/thread_media"
	threadpollsvciface "github.com/sunibgram/domain/service/thread_poll"
	ctrlshared "github.com/sunibgram/webapi/controller/_shared"
	threadctrl "github.com/sunibgram/webapi/controller/thread"
	threadpollctrl "github.com/sunibgram/webapi/controller/thread_poll"
	authdto "github.com/sunibgram/webapi/dto/auth"
	threaddto "github.com/sunibgram/webapi/dto/thread"
)

type CommunityThreadController struct {
	threadService   threadsvciface.IThreadService
	mediaService    threadmediasvciface.IThreadMediaService
	pollService     threadpollsvciface.IThreadPollService
	communityPinSvc communitythreadpinsvciface.ICommunityThreadPinService
	posts           ctrlshared.Posts
}

func NewCommunityThreadController(threadService threadsvciface.IThreadService, mediaService threadmediasvciface.IThreadMediaService, pollService threadpollsvciface.IThreadPollService, communityPinSvc communitythreadpinsvciface.ICommunityThreadPinService, posts ctrlshared.Posts) *CommunityThreadController {
	return &CommunityThreadController{threadService: threadService, mediaService: mediaService, pollService: pollService, communityPinSvc: communityPinSvc, posts: posts}
}

func parseSort(ctx *fiber.Ctx) (threadmodel.ListSort, bool) {
	switch ctx.Query("sort", "latest") {
	case "latest":
		return threadmodel.ListRecent, true
	case "top":
		return threadmodel.ListTop, true
	case "likes":
		return threadmodel.ListLikes, true
	}
	_ = ctx.Status(fiber.StatusBadRequest).JSON(authdto.ErrorResponse{Message: "invalid sort; allowed: top, latest, likes"})
	return "", false
}

// GetCommunityThreads lists the posts of one community, with the post its admins pinned on top.
func (c *CommunityThreadController) GetCommunityThreads(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}
	communityID, ok := ctrlshared.ParseIDParam(ctx, "id", "community")
	if !ok {
		return nil
	}
	sort, ok := parseSort(ctx)
	if !ok {
		return nil
	}
	cursor, limit := ctrlshared.ParseCursor(ctx)
	page, err := c.threadService.List(ctx.Context(), claims.UserID, threadmodel.ListFilter{CommunityID: communityID, Sort: sort}, cursor, limit)
	if err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}
	pinned := false
	if pin, _ := c.communityPinSvc.GetPinned(communityID); pin != nil {
		pinned = c.posts.PinFirst(page, claims.UserID, pin.ThreadID, cursor == "")
	}
	res := c.posts.Page(page, claims.UserID)
	if pinned {
		res.Data[0].PinnedByAdmin = &pinned
	}
	return ctx.JSON(res)
}

func (c *CommunityThreadController) GetCommunityThreadMedia(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}
	communityID, ok := ctrlshared.ParseIDParam(ctx, "id", "community")
	if !ok {
		return nil
	}
	cursor, limit := ctrlshared.ParseCursor(ctx)
	page, err := c.threadService.List(ctx.Context(), claims.UserID, threadmodel.ListFilter{CommunityID: communityID, HasMedia: true}, cursor, limit)
	return c.posts.SendMediaPage(ctx, page, err)
}

func (c *CommunityThreadController) GetMyCommunityThreads(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}
	cursor, limit := ctrlshared.ParseCursor(ctx)
	page, err := c.threadService.List(ctx.Context(), claims.UserID, threadmodel.ListFilter{MyCommunities: true}, cursor, limit)
	return c.posts.SendPage(ctx, claims.UserID, page, err)
}

// GetAllCommunityThreads lists posts from every community the viewer may read. A query also
// matches the name of the community.
func (c *CommunityThreadController) GetAllCommunityThreads(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}
	sort, ok := parseSort(ctx)
	if !ok {
		return nil
	}
	filter := threadmodel.ListFilter{AnyCommunity: true, CommunityNames: true, Query: ctx.Query("query"), Sort: sort}
	if raw := ctx.Query("category"); raw != "" {
		id, err := uuid.Parse(raw)
		if err != nil {
			return ctx.Status(fiber.StatusBadRequest).JSON(authdto.ErrorResponse{Message: "invalid category id"})
		}
		filter.CategoryID = &id
	}
	cursor, limit := ctrlshared.ParseCursor(ctx)
	page, err := c.threadService.List(ctx.Context(), claims.UserID, filter, cursor, limit)
	return c.posts.SendPage(ctx, claims.UserID, page, err)
}

func (c *CommunityThreadController) CreateCommunityThread(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}

	communityID, ok := ctrlshared.ParseIDParam(ctx, "communityID", "community")
	if !ok {
		return nil
	}

	files := threadctrl.ThreadMediaFiles(ctx)
	if err := threadmediamodel.ValidateThreadMediaCount(len(files)); err != nil {
		return ctx.Status(fiber.StatusUnprocessableEntity).JSON(authdto.ErrorResponse{Message: err.Error()})
	}

	content := ctx.FormValue("content")
	eventID, eventIDPresent, err := threadctrl.ParseOptionalEventID(ctx)
	if err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}

	pollInput, _, hasPoll, err := threadpollctrl.ParseCreatePollFromMultipart(ctx)
	if err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}

	if content == "" && !eventIDPresent && len(files) == 0 && !hasPoll {
		var req threaddto.CreateThreadRequest
		if err := ctx.BodyParser(&req); err != nil {
			return ctx.Status(fiber.StatusBadRequest).JSON(authdto.ErrorResponse{Message: "invalid request body"})
		}
		content = req.Content
		eventID = req.EventID
	}

	thread, err := c.threadService.CreateCommunityThread(ctx.Context(), communityID, claims.UserID, content, eventID)
	if err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}

	if len(files) > 0 {
		if _, err := c.mediaService.Upload(ctx.Context(), thread.ThreadID, claims.UserID, files); err != nil {
			_ = c.threadService.Delete(ctx.Context(), thread.ThreadID, claims.UserID)
			return ctrlshared.HandleServiceError(ctx, err)
		}
	}

	if hasPoll {
		if _, err := c.pollService.Create(ctx.Context(), thread.ThreadID, claims.UserID, pollInput); err != nil {
			_ = c.mediaService.DeleteByThread(ctx.Context(), thread.ThreadID)
			_ = c.threadService.Delete(ctx.Context(), thread.ThreadID, claims.UserID)
			return ctrlshared.HandleServiceError(ctx, err)
		}
	}

	return ctx.Status(fiber.StatusCreated).JSON(fiber.Map{
		"message": "community thread created successfully",
	})
}
