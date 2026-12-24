package threadctrl

import (
	"errors"
	"mime/multipart"
	"strconv"
	"strings"

	"github.com/gofiber/fiber/v2"

	threadmodel "github.com/sunibgram/domain/model/thread"
	threadmediamodel "github.com/sunibgram/domain/model/thread_media"
	threadpollmodel "github.com/sunibgram/domain/model/thread_poll"
	usermodel "github.com/sunibgram/domain/model/user"
	followsvciface "github.com/sunibgram/domain/service/follow"
	threadsvciface "github.com/sunibgram/domain/service/thread"
	threadmediasvciface "github.com/sunibgram/domain/service/thread_media"
	threadpinsvciface "github.com/sunibgram/domain/service/thread_pin"
	threadpollsvciface "github.com/sunibgram/domain/service/thread_poll"
	userprofilesvciface "github.com/sunibgram/domain/service/user_profile"
	ctrlshared "github.com/sunibgram/webapi/controller/_shared"
	threadpollctrl "github.com/sunibgram/webapi/controller/thread_poll"
	authdto "github.com/sunibgram/webapi/dto/auth"
	followdto "github.com/sunibgram/webapi/dto/follow"
	threaddto "github.com/sunibgram/webapi/dto/thread"
)

type ThreadController struct {
	threadService    threadsvciface.IThreadService
	mediaService     threadmediasvciface.IThreadMediaService
	threadPinService threadpinsvciface.IThreadPinService
	profileService   userprofilesvciface.IUserProfileService
	pollService      threadpollsvciface.IThreadPollService
	followService    followsvciface.IFollowService
	posts            ctrlshared.Posts
}

func NewThreadController(threadService threadsvciface.IThreadService, mediaService threadmediasvciface.IThreadMediaService, threadPinService threadpinsvciface.IThreadPinService, profileService userprofilesvciface.IUserProfileService, pollService threadpollsvciface.IThreadPollService, followService followsvciface.IFollowService, posts ctrlshared.Posts) *ThreadController {
	return &ThreadController{threadService: threadService, mediaService: mediaService, threadPinService: threadPinService, profileService: profileService, pollService: pollService, followService: followService, posts: posts}
}

func (c *ThreadController) Create(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}

	content := ctrlshared.FormText(ctx, "content")
	files := ThreadMediaFiles(ctx)
	if err := threadmediamodel.ValidateThreadMediaCount(len(files)); err != nil {
		return ctx.Status(fiber.StatusUnprocessableEntity).JSON(authdto.ErrorResponse{Message: err.Error()})
	}

	parentID, quoteID := FormID(ctx, "parent_id"), FormID(ctx, "quote_id")
	eventID, _, err := ParseOptionalEventID(ctx)
	if err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}

	var replyPermission *string
	if raw := strings.TrimSpace(ctx.FormValue("reply_permission")); raw != "" {
		replyPermission = &raw
	}

	pollInput, _, hasPoll, err := threadpollctrl.ParseCreatePollFromMultipart(ctx)
	if err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}
	if hasPoll && parentID != nil {
		return ctx.Status(fiber.StatusBadRequest).JSON(authdto.ErrorResponse{Message: "polls are only allowed on post-type threads"})
	}

	if strings.TrimSpace(content) == "" && len(files) == 0 && !hasPoll {
		return ctx.Status(fiber.StatusBadRequest).JSON(authdto.ErrorResponse{Message: "post is empty"})
	}

	forADay := ctx.FormValue("day") == "true"
	if forADay && hasPoll {
		return ctx.Status(fiber.StatusBadRequest).JSON(authdto.ErrorResponse{Message: "a 24-hour post cannot have a poll"})
	}

	media, poll, drop, err := UploadParts(ctx, c.mediaService, c.pollService, files, pollInput, hasPoll)
	if err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}
	thread, err := c.threadService.Create(ctx.UserContext(), claims.UserID, content, parentID, quoteID, eventID, replyPermission, forADay, media, poll)
	if err != nil {
		drop()
		return ctrlshared.HandleServiceError(ctx, err)
	}

	return c.posts.SendNew(ctx, claims.UserID, thread.ThreadID)
}

// UploadParts stores the files of a new post before the post is saved. Call drop when it is not saved.
func UploadParts(ctx *fiber.Ctx, mediaService threadmediasvciface.IThreadMediaService, pollService threadpollsvciface.IThreadPollService,
	files []*multipart.FileHeader, pollInput threadpollsvciface.CreatePollInput, hasPoll bool,
) (media []threadmediamodel.ThreadMedia, poll *threadpollmodel.ThreadPoll, drop func(), err error) {
	drop = func() {
		mediaService.Drop(ctx.UserContext(), media)
		if poll != nil {
			pollService.Drop(ctx.UserContext(), poll)
		}
	}
	if len(files) > 0 {
		if media, err = mediaService.Upload(ctx.UserContext(), files); err != nil {
			return nil, nil, drop, err
		}
	}
	if hasPoll {
		if poll, err = pollService.Prepare(ctx.UserContext(), pollInput); err != nil {
			mediaService.Drop(ctx.UserContext(), media)
			return nil, nil, drop, err
		}
	}
	return media, poll, drop, nil
}

// GetRoots is the For you feed.
func (c *ThreadController) GetRoots(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}
	cursor, limit := ctrlshared.ParseCursor(ctx)
	var lastID uint
	if cursor == "" {
		// Read before the feed, so a post that arrives in between is counted as new.
		var err error
		if lastID, err = c.threadService.LastID(ctx.UserContext()); err != nil {
			return ctrlshared.HandleServiceError(ctx, err)
		}
	}
	page, err := c.threadService.ForYou(ctx.UserContext(), claims.UserID, cursor, limit)
	if err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}
	res := c.posts.Page(page, claims.UserID)
	res.Meta.LastID = lastID
	return ctx.JSON(res)
}

// GetNewFeedCount says how many posts arrived after since_id, up to 100.
func (c *ThreadController) GetNewFeedCount(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}
	sinceID, _ := strconv.ParseUint(ctx.Query("since_id"), 10, 63)
	count, err := c.threadService.CountNew(ctx.UserContext(), claims.UserID, uint(sinceID))
	if err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}
	return ctx.JSON(fiber.Map{"count": count})
}

// MarkSeen saves which posts were on screen, at most 50 at a time.
func (c *ThreadController) MarkSeen(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}
	var req threaddto.SeenRequest
	if err := ctx.BodyParser(&req); err != nil || len(req.Posts) == 0 || len(req.Posts) > 50 {
		return ctx.Status(fiber.StatusBadRequest).JSON(authdto.ErrorResponse{Message: "invalid request body"})
	}
	for i := range req.Posts {
		req.Posts[i].Clean()
	}
	if err := c.threadService.MarkSeen(ctx.UserContext(), claims.UserID, req.Posts); err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}
	return ctx.SendStatus(fiber.StatusNoContent)
}

// Visit counts that the reader opened the author's profile from a post, or followed them from it.
func (c *ThreadController) Visit(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}
	threadID, ok := ctrlshared.ParseIDParam(ctx, "id", "thread")
	if !ok {
		return nil
	}
	if err := c.threadService.MarkVisit(ctx.UserContext(), claims.UserID, threadID, ctx.QueryBool("followed")); err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}
	return ctx.SendStatus(fiber.StatusNoContent)
}

// Hide is the Not interested button.
func (c *ThreadController) Hide(ctx *fiber.Ctx) error {
	return c.setHidden(ctx, c.threadService.Hide)
}

func (c *ThreadController) Unhide(ctx *fiber.Ctx) error {
	return c.setHidden(ctx, c.threadService.Unhide)
}

func (c *ThreadController) setHidden(ctx *fiber.Ctx, set func(viewerID, threadID uint) error) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}
	id, ok := ctrlshared.ParseIDParam(ctx, "id", "thread")
	if !ok {
		return nil
	}
	if err := set(claims.UserID, id); err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}
	return ctx.SendStatus(fiber.StatusNoContent)
}

func (c *ThreadController) GetByID(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}
	id, ok := ctrlshared.ParseIDParam(ctx, "id", "thread")
	if !ok {
		return nil
	}
	thread, err := c.threadService.GetByID(claims.UserID, id)
	if err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}
	return ctx.JSON(c.posts.Items([]threadmodel.Thread{*thread}, nil, claims.UserID)[0])
}

// GetChain is an open post with its replies, best replies first unless sort=recent.
func (c *ThreadController) GetChain(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}
	id, ok := ctrlshared.ParseIDParam(ctx, "id", "thread")
	if !ok {
		return nil
	}
	sort := threadmodel.ListTop
	if ctx.Query("sort") == "recent" {
		sort = threadmodel.ListRecent
	}
	cursor, limit := ctrlshared.ParseCursor(ctx)
	page, err := c.threadService.GetChain(ctx.UserContext(), claims.UserID, id, sort, cursor, limit)
	var hidden *threadmodel.HiddenError
	if errors.As(err, &hidden) {
		return ctx.Status(fiber.StatusForbidden).JSON(fiber.Map{"message": hidden.Error(), "hidden": hidden})
	}
	return c.posts.SendPage(ctx, claims.UserID, page, err)
}

func (c *ThreadController) Update(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}

	id, ok := ctrlshared.ParseIDParam(ctx, "id", "thread")
	if !ok {
		return nil
	}

	if threadpollctrl.HasPollFieldsInForm(ctx) {
		return ctx.Status(fiber.StatusBadRequest).JSON(authdto.ErrorResponse{Message: "poll cannot be edited"})
	}

	content := ctrlshared.FormText(ctx, "content")

	if _, err := c.threadService.Update(ctx.UserContext(), id, claims.UserID, content); err != nil {
		if err.Error() == "forbidden" {
			return ctx.Status(fiber.StatusForbidden).JSON(authdto.ErrorResponse{Message: "forbidden"})
		}
		return ctrlshared.HandleServiceError(ctx, err)
	}

	keepIDs, keepSent, err := parseKeepMediaIDs(ctx)
	if err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}
	files := ThreadMediaFiles(ctx)
	if err := threadmediamodel.ValidateThreadMediaCount(len(keepIDs) + len(files)); err != nil {
		return ctx.Status(fiber.StatusUnprocessableEntity).JSON(authdto.ErrorResponse{Message: err.Error()})
	}
	if keepSent || len(files) > 0 {
		if err := c.mediaService.UpdateGranular(ctx.UserContext(), id, claims.UserID, keepIDs, files); err != nil {
			return ctrlshared.HandleServiceError(ctx, err)
		}
	}

	return ctx.Status(fiber.StatusOK).JSON(fiber.Map{"message": "thread updated successfully"})
}

func (c *ThreadController) UpdateReplyPermission(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}

	id, ok := ctrlshared.ParseIDParam(ctx, "id", "thread")
	if !ok {
		return nil
	}

	var req threaddto.UpdateReplyPermissionRequest
	if err := ctx.BodyParser(&req); err != nil {
		return ctx.Status(fiber.StatusBadRequest).JSON(authdto.ErrorResponse{Message: "invalid request body"})
	}

	if err := c.threadService.UpdateReplyPermission(ctx.UserContext(), id, claims.UserID, req.ReplyPermission); err != nil {
		switch err.Error() {
		case "forbidden":
			return ctx.Status(fiber.StatusForbidden).JSON(authdto.ErrorResponse{Message: "forbidden"})
		case "thread not found":
			return ctx.Status(fiber.StatusNotFound).JSON(authdto.ErrorResponse{Message: err.Error()})
		default:
			return ctrlshared.HandleServiceError(ctx, err)
		}
	}

	return ctx.Status(fiber.StatusOK).JSON(fiber.Map{"message": "reply permission updated successfully"})
}

func (c *ThreadController) Delete(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}

	id, ok := ctrlshared.ParseIDParam(ctx, "id", "thread")
	if !ok {
		return nil
	}

	if err := c.threadService.Delete(ctx.UserContext(), id, claims.UserID); err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}

	return ctx.Status(fiber.StatusOK).JSON(fiber.Map{"message": "thread deleted successfully"})
}

func (c *ThreadController) GetFollowingFeed(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}
	cursor, limit := ctrlshared.ParseCursor(ctx)
	page, err := c.threadService.List(ctx.UserContext(), claims.UserID, threadmodel.ListFilter{Following: true}, cursor, limit)
	return c.posts.SendPage(ctx, claims.UserID, page, err)
}

func (c *ThreadController) GetMyPosts(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}
	userID, ok := ctrlshared.ParseIDParam(ctx, "userID", "user")
	if !ok {
		return nil
	}
	cursor, limit := ctrlshared.ParseCursor(ctx)
	page, err := c.threadService.List(ctx.UserContext(), claims.UserID, threadmodel.ListFilter{
		AuthorID: userID,
		Types:    []threadmodel.ThreadType{threadmodel.ThreadTypePost},
	}, cursor, limit)
	if err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}
	pinnedID, err := c.threadPinService.PinnedThreadID(userID)
	if err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}
	pinned := c.posts.PinFirst(page, claims.UserID, pinnedID, cursor == "")
	res := c.posts.Page(page, claims.UserID)
	if pinned {
		res.Data[0].IsPinned = true
	}
	return ctx.JSON(res)
}

func (c *ThreadController) GetMyReplies(ctx *fiber.Ctx) error {
	return c.sendPostsOf(ctx, threadmodel.ThreadTypeReply)
}

func (c *ThreadController) GetUserReposts(ctx *fiber.Ctx) error {
	return c.sendPostsOf(ctx, threadmodel.ThreadTypeRepost)
}

func (c *ThreadController) sendPostsOf(ctx *fiber.Ctx, kind threadmodel.ThreadType) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}
	userID, ok := ctrlshared.ParseIDParam(ctx, "userID", "user")
	if !ok {
		return nil
	}
	cursor, limit := ctrlshared.ParseCursor(ctx)
	page, err := c.threadService.List(ctx.UserContext(), claims.UserID, threadmodel.ListFilter{
		AuthorID: userID,
		Types:    []threadmodel.ThreadType{kind},
	}, cursor, limit)
	return c.posts.SendPage(ctx, claims.UserID, page, err)
}

// GetReactions answers with who liked or reposted a post. ?kind=likes|reposts, or both without it.
func (c *ThreadController) GetReactions(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}
	id, ok := ctrlshared.ParseIDParam(ctx, "id", "thread")
	if !ok {
		return nil
	}
	page, limit := ctrlshared.ParsePageCursor(ctx)
	reactions, quotes, err := c.threadService.Reactions(ctx.UserContext(), claims.UserID, id, ctx.Query("kind"), page, limit)
	if err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}
	users := make([]usermodel.User, len(reactions))
	for i := range reactions {
		users[i] = reactions[i].User
	}
	people, err := ctrlshared.PeopleWithFollow(c.profileService, c.followService, claims.UserID, users)
	if err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}
	data := make([]followdto.ReactionResponse, len(people))
	for i := range people {
		data[i] = followdto.ReactionResponse{FollowUserResponse: people[i], Liked: reactions[i].Liked, Reposted: reactions[i].Reposted}
	}
	meta := ctrlshared.NextPage(page, limit, len(data))
	if page == 1 {
		meta["quotes"] = quotes
	}
	return ctx.JSON(fiber.Map{"data": data, "meta": meta})
}

func (c *ThreadController) GetQuotes(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}
	id, ok := ctrlshared.ParseIDParam(ctx, "id", "thread")
	if !ok {
		return nil
	}
	cursor, limit := ctrlshared.ParseCursor(ctx)
	page, err := c.threadService.Quotes(ctx.UserContext(), claims.UserID, id, cursor, limit)
	return c.posts.SendPage(ctx, claims.UserID, page, err)
}

func (c *ThreadController) GetMyMediaThread(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}
	userID, ok := ctrlshared.ParseIDParam(ctx, "userId", "user")
	if !ok {
		return nil
	}
	cursor, limit := ctrlshared.ParseCursor(ctx)
	page, err := c.threadService.List(ctx.UserContext(), claims.UserID, threadmodel.ListFilter{AuthorID: userID, HasMedia: true}, cursor, limit)
	return c.posts.SendMediaPage(ctx, page, err)
}

func ThreadMediaFiles(ctx *fiber.Ctx) []*multipart.FileHeader {
	form, err := ctx.MultipartForm()
	if err != nil || form == nil {
		return nil
	}
	return form.File["files"]
}

func parseKeepMediaIDs(ctx *fiber.Ctx) ([]uint, bool, error) {
	var values []string
	sent := false

	form, err := ctx.MultipartForm()
	if err == nil && form != nil {
		if raw, ok := form.Value["keep_media_ids"]; ok {
			values = append(values, raw...)
			sent = true
		}
	}

	if !sent {
		if raw := ctx.FormValue("keep_media_ids"); raw != "" {
			values = append(values, raw)
			sent = true
		}
	}

	if !sent {
		return nil, false, nil
	}

	ids := make([]uint, 0, len(values))
	seen := make(map[uint]struct{}, len(values))
	for _, value := range values {
		for _, part := range strings.Split(value, ",") {
			part = strings.TrimSpace(part)
			if part == "" {
				continue
			}
			id, err := strconv.ParseUint(part, 10, 64)
			if err != nil || id == 0 {
				return nil, true, errInvalidKeepMediaID()
			}
			mediaID := uint(id)
			if _, ok := seen[mediaID]; ok {
				continue
			}
			seen[mediaID] = struct{}{}
			ids = append(ids, mediaID)
		}
	}

	return ids, true, nil
}

func errInvalidKeepMediaID() error {
	return fiber.NewError(fiber.StatusBadRequest, "invalid keep_media_ids")
}

// FormID reads an optional id from a form. Nil when it is missing or not a number.
func FormID(ctx *fiber.Ctx, name string) *uint {
	id, err := strconv.ParseUint(ctx.FormValue(name), 10, 64)
	if err != nil {
		return nil
	}
	v := uint(id)
	return &v
}

func ParseOptionalEventID(ctx *fiber.Ctx) (*string, bool, error) {
	raw, ok := formValueWithPresence(ctx, "event_id")
	if !ok {
		raw, ok = formValueWithPresence(ctx, "eventId")
	}
	if !ok {
		return nil, false, nil
	}
	raw = strings.TrimSpace(raw)
	if raw == "" {
		return nil, true, nil
	}
	return &raw, true, nil
}

func formValueWithPresence(ctx *fiber.Ctx, key string) (string, bool) {
	if form, err := ctx.MultipartForm(); err == nil && form != nil {
		if raw, ok := form.Value[key]; ok {
			if len(raw) == 0 {
				return "", true
			}
			return raw[0], true
		}
	}

	body := ctx.Request().PostArgs()
	if body.Has(key) {
		return string(body.Peek(key)), true
	}
	return "", false
}
