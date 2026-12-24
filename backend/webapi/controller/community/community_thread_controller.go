package communityctrl

import (
	"github.com/gofiber/fiber/v2"

	threadmodel "github.com/sunibgram/domain/model/thread"
	communitythreadpinsvciface "github.com/sunibgram/domain/service/community_thread_pin"
	threadsvciface "github.com/sunibgram/domain/service/thread"
	threadmediasvciface "github.com/sunibgram/domain/service/thread_media"
	threadpollsvciface "github.com/sunibgram/domain/service/thread_poll"
	ctrlshared "github.com/sunibgram/webapi/controller/_shared"
	threadctrl "github.com/sunibgram/webapi/controller/thread"
	authdto "github.com/sunibgram/webapi/dto/auth"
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
	page, err := c.threadService.List(ctx.UserContext(), claims.UserID, threadmodel.ListFilter{CommunityID: communityID, Sort: sort}, cursor, limit)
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
	page, err := c.threadService.List(ctx.UserContext(), claims.UserID, threadmodel.ListFilter{CommunityID: communityID, HasMedia: true}, cursor, limit)
	return c.posts.SendMediaPage(ctx, page, err)
}

// RemoveThread lets an admin take a post out of the community.
func (c *CommunityThreadController) RemoveThread(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}
	communityID, ok := ctrlshared.ParseIDParam(ctx, "id", "community")
	if !ok {
		return nil
	}
	threadID, ok := ctrlshared.ParseIDParam(ctx, "threadId", "thread")
	if !ok {
		return nil
	}
	if err := c.threadService.RemoveFromCommunity(ctx.UserContext(), communityID, claims.UserID, threadID); err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}
	return ctx.JSON(fiber.Map{"message": "thread removed from community successfully"})
}

func (c *CommunityThreadController) CreateCommunityThread(ctx *fiber.Ctx) error {
	communityID, ok := ctrlshared.ParseIDParam(ctx, "communityID", "community")
	if !ok {
		return nil
	}
	return threadctrl.CreatePost(ctx, c.threadService, c.mediaService, c.pollService, c.posts, &communityID)
}
