package feedbackctrl

import (
	"log"
	"mime/multipart"
	"strconv"
	"time"

	"github.com/gofiber/fiber/v2"
	"github.com/google/uuid"

	feedbackmodel "github.com/sunibgram/domain/model/feedback"
	feedbackmediamodel "github.com/sunibgram/domain/model/feedback_media"
	feedbacksvciface "github.com/sunibgram/domain/service/feedback"
	feedbackmediasvciface "github.com/sunibgram/domain/service/feedback_media"
	userprofilesvciface "github.com/sunibgram/domain/service/user_profile"
	"github.com/sunibgram/infrastructure/cache"
	"github.com/sunibgram/infrastructure/ratelimit"
	ctrlshared "github.com/sunibgram/webapi/controller/_shared"
	utils "github.com/sunibgram/webapi/dto/_shared"
	authdto "github.com/sunibgram/webapi/dto/auth"
	feedbackdto "github.com/sunibgram/webapi/dto/feedback"
	webapiutils "github.com/sunibgram/webapi/utils"
)

type FeedbackController struct {
	svc        feedbacksvciface.IFeedbackService
	mediaSvc   feedbackmediasvciface.IFeedbackMediaService
	profileSvc userprofilesvciface.IUserProfileService
	cache      *cache.Cache
	crashes    *ratelimit.RateLimiter
}

func NewFeedbackController(svc feedbacksvciface.IFeedbackService, mediaSvc feedbackmediasvciface.IFeedbackMediaService, profileSvc userprofilesvciface.IUserProfileService, c *cache.Cache) *FeedbackController {
	return &FeedbackController{svc: svc, mediaSvc: mediaSvc, profileSvc: profileSvc, cache: c, crashes: ratelimit.New(c, "crash", 20, time.Hour)}
}

// FeedbackMediaFiles extracts the "files" multipart field, if present.
func FeedbackMediaFiles(ctx *fiber.Ctx) []*multipart.FileHeader {
	form, err := ctx.MultipartForm()
	if err != nil || form == nil {
		return nil
	}
	return form.File["files"]
}

func (c *FeedbackController) Create(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}
	files := FeedbackMediaFiles(ctx)
	if err := feedbackmediamodel.ValidateFeedbackMediaCount(len(files)); err != nil {
		return ctx.Status(fiber.StatusUnprocessableEntity).JSON(authdto.ErrorResponse{Message: err.Error()})
	}

	id, err := c.svc.Create(claims.UserID, ctx.FormValue("type"), ctrlshared.FormText(ctx, "body"))
	if err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}

	if len(files) > 0 {
		if _, err := c.mediaSvc.Upload(ctx.UserContext(), id, files); err != nil {
			// Roll back the feedback so we don't leave it imageless.
			_ = c.svc.Delete(id)
			return ctrlshared.HandleServiceError(ctx, err)
		}
	}
	return ctx.Status(fiber.StatusCreated).JSON(fiber.Map{"message": "feedback created successfully"})
}

func (c *FeedbackController) List(ctx *fiber.Ctx) error {
	page, limit := ctrlshared.ParsePagination(ctx)
	items, total, err := c.svc.List(ctx.Query("type"), ctx.Query("status"), ctx.Query("q"), page, limit)
	if err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}

	authorIDs := make([]uint, len(items))
	ids := make([]uuid.UUID, len(items))
	for i, item := range items {
		authorIDs[i], ids[i] = item.UserID, item.ID
	}
	fb := webapiutils.FeedBuilder{ProfileSvc: c.profileSvc, Cache: c.cache}
	fb.LoadAvatarsForUserIDs(authorIDs)
	images := c.imagesByFeedbackID(ids)

	data := make([]feedbackdto.FeedbackResponse, len(items))
	for i := range items {
		data[i] = toResponse(&items[i], fb, images[items[i].ID])
	}
	return ctx.JSON(feedbackdto.PaginatedFeedbackResponse{
		Data: data,
		Meta: feedbackdto.FeedbackListMeta{Total: total, Page: page, Limit: limit},
	})
}

func (c *FeedbackController) UpdateStatus(ctx *fiber.Ctx) error {
	id, err := uuid.Parse(ctx.Params("id"))
	if err != nil {
		return ctx.Status(fiber.StatusBadRequest).JSON(authdto.ErrorResponse{Message: "invalid feedback id"})
	}
	var req feedbackdto.UpdateStatusRequest
	if err := ctx.BodyParser(&req); err != nil {
		return ctx.Status(fiber.StatusBadRequest).JSON(authdto.ErrorResponse{Message: "invalid request body"})
	}
	if err := c.svc.UpdateStatus(id, req.Status); err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}
	return ctx.JSON(fiber.Map{"message": "feedback status updated successfully"})
}

func (c *FeedbackController) imagesByFeedbackID(ids []uuid.UUID) map[uuid.UUID][]string {
	out := make(map[uuid.UUID][]string, len(ids))
	if len(ids) == 0 {
		return out
	}
	media, err := c.mediaSvc.GetByFeedbackIDs(ids)
	if err != nil {
		return out
	}
	for _, m := range media {
		out[m.FeedbackID] = append(out[m.FeedbackID], c.mediaSvc.GetURL(m.ObjectName))
	}
	return out
}

func toResponse(f *feedbackmodel.Feedback, fb webapiutils.FeedBuilder, images []string) feedbackdto.FeedbackResponse {
	author := fb.AuthorField(f.User)
	return feedbackdto.FeedbackResponse{
		ID:     f.ID.String(),
		Type:   f.Type,
		Body:   f.Body,
		Status: f.Status,
		Images: images,
		Author: feedbackdto.FeedbackAuthor{
			UserID:     author.ID,
			Username:   author.Username,
			Name:       author.Name,
			UserAvatar: author.AvatarURL,
		},
		CreatedAt: utils.Wrap(f.CreatedAt),
		UpdatedAt: utils.Wrap(f.UpdatedAt),
	}
}

// Crash writes a page that could not be drawn to the server log, without who it was.
func (c *FeedbackController) Crash(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}
	var req feedbackdto.CrashRequest
	if err := ctx.BodyParser(&req); err != nil || req.Message == "" || len(req.Message) > 1200 || len(req.Stack) > 4000 || len(req.Page) > 300 {
		return ctx.Status(fiber.StatusBadRequest).JSON(authdto.ErrorResponse{Message: "invalid request body"})
	}
	if err := c.crashes.Allow(strconv.FormatUint(uint64(claims.UserID), 10)); err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}
	// %q keeps it one line, so nobody can write lines of their own into the log.
	log.Printf("BROWSER CRASH page=%q message=%q browser=%q stack=%q", req.Page, req.Message, ctx.Get(fiber.HeaderUserAgent), req.Stack)
	return ctx.SendStatus(fiber.StatusNoContent)
}
