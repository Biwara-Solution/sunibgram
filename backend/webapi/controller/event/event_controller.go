package eventctrl

import (
	"context"
	"log"
	"strconv"
	"strings"

	"github.com/gofiber/fiber/v2"

	eventreviewmodel "github.com/sunibgram/domain/model/event_review"
	rolemodel "github.com/sunibgram/domain/model/role"
	threadmodel "github.com/sunibgram/domain/model/thread"
	eventsvciface "github.com/sunibgram/domain/service/event"
	eventthreadpinsvciface "github.com/sunibgram/domain/service/event_thread_pin"
	ctrlshared "github.com/sunibgram/webapi/controller/_shared"
	utils "github.com/sunibgram/webapi/dto/_shared"
	authdto "github.com/sunibgram/webapi/dto/auth"
	eventdto "github.com/sunibgram/webapi/dto/event"
	eventreviewdto "github.com/sunibgram/webapi/dto/event_review"
	threaddto "github.com/sunibgram/webapi/dto/thread"
	"github.com/sunibgram/webapi/middleware"
)

type EventController struct {
	eventService      eventsvciface.IEventService
	eventThreadPinSvc eventthreadpinsvciface.IEventThreadPinService
	posts             ctrlshared.Posts
}

func NewEventController(eventService eventsvciface.IEventService, eventThreadPinSvc eventthreadpinsvciface.IEventThreadPinService, posts ctrlshared.Posts) *EventController {
	return &EventController{eventService: eventService, eventThreadPinSvc: eventThreadPinSvc, posts: posts}
}

func (c *EventController) Create(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}
	input, err := parseInput(ctx)
	if err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}
	event, err := c.eventService.Create(ctx.Context(), claims.UserID, input)
	if err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}
	return c.sendSaved(ctx, fiber.StatusCreated, event, claims.Username)
}

func (c *EventController) Update(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}
	input, err := parseInput(ctx)
	if err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}
	event, err := c.eventService.Update(ctx.Context(), ctx.Params("id"), claims.UserID, input)
	if err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}
	return c.sendSaved(ctx, fiber.StatusOK, event, claims.Username)
}

func (c *EventController) sendSaved(ctx *fiber.Ctx, status int, event *threadmodel.Event, username string) error {
	return ctx.Status(status).JSON(c.toResponse(event, c.audienceMini(event.ID), &eventdto.OrganiserResponse{UserID: event.UserID, Username: username}))
}

// List is every list of events outside the admin pages: the calendar, search, my events and the
// events I go to.
func (c *EventController) List(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}
	page, limit := ctrlshared.ParsePageCursor(ctx)
	show := ctx.Query("show")
	events, err := c.eventService.List(ctx.Context(), claims.UserID, threadmodel.EventFilter{
		When:     ctx.Query("when"),
		Query:    strings.TrimSpace(ctx.Query("q")),
		CampusID: uint(max(ctx.QueryInt("campus"), 0)),
		Mine:     show == "mine",
		Joined:   show == "joined",
	}, page, limit)
	if err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}
	ids := make([]string, len(events))
	for i := range events {
		ids[i] = events[i].ID
	}
	audience := c.audienceMini(ids...)
	data := make([]eventdto.EventResponse, len(events))
	for i := range events {
		data[i] = c.toItemResponse(&events[i], audience, claims.UserID)
	}
	return ctx.JSON(fiber.Map{"data": data, "meta": ctrlshared.NextPage(page, limit, len(events))})
}

func (c *EventController) Get(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}
	isAdmin := claims.RoleName == rolemodel.RoleAdmin
	event, err := c.eventService.Get(ctx.Context(), ctx.Params("id"), claims.UserID, isAdmin)
	if err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}
	res := eventdto.EventDetailResponse{
		EventResponse: c.toItemResponse(event, c.audienceMini(event.ID), claims.UserID),
		Docs:          c.docs(ctx.Context(), &event.Event),
		ReviewNote:    event.ReviewNote,
	}
	if isAdmin {
		reviews, err := c.eventService.GetReviews(event.ID)
		if err != nil {
			return ctrlshared.HandleServiceError(ctx, err)
		}
		res.Notes = toNotes(reviews)
	}
	return ctx.JSON(res)
}

func (c *EventController) Delete(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}
	eventID := ctx.Params("id")
	if err := c.eventService.Delete(ctx.Context(), eventID, claims.UserID, claims.RoleName == rolemodel.RoleAdmin); err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}
	log.Printf("AUDIT event_delete user_id=%d event_id=%s ip=%s", claims.UserID, eventID, middleware.ClientIP(ctx))
	return ctx.JSON(fiber.Map{"message": "event deleted successfully"})
}

func (c *EventController) GetThreads(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}
	eventID := ctx.Params("id")
	cursor, limit := ctrlshared.ParseCursor(ctx)
	page, err := c.eventService.GetThreads(ctx.Context(), claims.UserID, eventID, ctx.Query("sort"), cursor, limit)
	if err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}
	pinned := false
	if pin, _ := c.eventThreadPinSvc.GetPinned(eventID); pin != nil {
		pinned = c.posts.PinFirst(page, claims.UserID, pin.ThreadID, cursor == "")
	}
	res := c.posts.Page(page, claims.UserID)
	if pinned {
		res.Data[0].PinnedByEventAdmin = &pinned
	}
	return ctx.JSON(res)
}

// requireAdmin has answered already when it returns false.
func requireAdmin(ctx *fiber.Ctx) (uint, bool) {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return 0, false
	}
	if claims.RoleName != rolemodel.RoleAdmin {
		_ = ctx.Status(fiber.StatusForbidden).JSON(authdto.ErrorResponse{Message: "forbidden"})
		return 0, false
	}
	return claims.UserID, true
}

func (c *EventController) ListForAdmin(ctx *fiber.Ctx) error {
	if _, ok := requireAdmin(ctx); !ok {
		return nil
	}
	page, limit := ctrlshared.ParsePagination(ctx)
	events, reviews, total, err := c.eventService.GetAdminEvents(ctx.Query("status"), ctx.Query("name"), page, limit)
	if err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}
	ids := make([]string, len(events))
	for i := range events {
		ids[i] = events[i].ID
	}
	audience := c.audienceMini(ids...)
	data := make([]eventdto.EventDetailResponse, len(events))
	for i := range events {
		data[i] = eventdto.EventDetailResponse{
			EventResponse: c.toResponse(&events[i], audience, nil),
			Docs:          c.docs(ctx.Context(), &events[i]),
			Notes:         toNotes(reviews[events[i].ID]),
		}
	}
	return ctx.JSON(eventdto.PaginatedEventDetailResponse{Data: data, Meta: threaddto.FeedMeta{Total: total, Page: page, Limit: limit}})
}

func (c *EventController) Approve(ctx *fiber.Ctx) error {
	return c.review(ctx, "event_approve", func(id string, adminID uint) error { return c.eventService.Approve(id, adminID) })
}

func (c *EventController) Decline(ctx *fiber.Ctx) error {
	return c.review(ctx, "event_decline", func(id string, adminID uint) error {
		var req eventreviewdto.DeclineEventRequest
		if err := ctx.BodyParser(&req); err != nil {
			return fiber.ErrBadRequest
		}
		return c.eventService.Decline(id, adminID, req.Reason)
	})
}

func (c *EventController) RequestRevision(ctx *fiber.Ctx) error {
	return c.review(ctx, "event_revision", func(id string, adminID uint) error {
		var req eventreviewdto.RevisionRequest
		if err := ctx.BodyParser(&req); err != nil {
			return fiber.ErrBadRequest
		}
		return c.eventService.RequestRevision(id, adminID, req.Note)
	})
}

func (c *EventController) review(ctx *fiber.Ctx, action string, save func(id string, adminID uint) error) error {
	adminID, ok := requireAdmin(ctx)
	if !ok {
		return nil
	}
	id := ctx.Params("id")
	if err := save(id, adminID); err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}
	log.Printf("AUDIT %s admin_id=%d event_id=%s ip=%s", action, adminID, id, middleware.ClientIP(ctx))
	return ctx.JSON(fiber.Map{"message": "event reviewed successfully"})
}

// audienceMini returns the campuses of the events, keyed by event id.
func (c *EventController) audienceMini(eventIDs ...string) map[string][]eventdto.FacultyLocationMini {
	out := map[string][]eventdto.FacultyLocationMini{}
	campuses, err := c.eventService.GetAudienceByEventIDs(eventIDs)
	if err != nil {
		log.Printf("event campuses not read: %v", err)
		return out
	}
	for id, locs := range campuses {
		for _, l := range locs {
			out[id] = append(out[id], eventdto.FacultyLocationMini{ID: l.ID, Name: l.Name, Region: l.Region, IsAllRegions: l.IsAllRegions})
		}
	}
	return out
}

func (c *EventController) toItemResponse(item *threadmodel.EventItem, audience map[string][]eventdto.FacultyLocationMini, viewerID uint) eventdto.EventResponse {
	res := c.toResponse(&item.Event, audience, &eventdto.OrganiserResponse{UserID: item.UserID, Username: item.OrganiserName})
	res.IsJoined = item.IsJoined
	if item.UserID != viewerID {
		res.GoingCount = nil
	}
	return res
}

func (c *EventController) toResponse(event *threadmodel.Event, audience map[string][]eventdto.FacultyLocationMini, organiser *eventdto.OrganiserResponse) eventdto.EventResponse {
	campuses := audience[event.ID]
	if campuses == nil {
		campuses = []eventdto.FacultyLocationMini{}
	}
	return eventdto.EventResponse{
		ID:          event.ID,
		UserID:      event.UserID,
		Title:       event.Title,
		Description: event.Description,
		Location:    event.Location,
		Type:        event.Type,
		Status:      event.Status,
		StartTime:   eventdto.EventTime{Time: event.StartTime},
		EndTime:     eventdto.EventTime{Time: event.EndTime},
		BannerURL:   ctrlshared.BuildMediaURL(event.BannerObjectName, c.eventService.GetURL),
		Audience:    campuses,
		Organiser:   organiser,
		GoingCount:  &event.ParticipantCount,
		CreatedAt:   utils.Wrap(event.CreatedAt),
		UpdatedAt:   utils.Wrap(event.UpdatedAt),
	}
}

func toNotes(reviews []eventreviewmodel.EventReview) []eventreviewdto.EventAdminReviewNoteResponse {
	out := make([]eventreviewdto.EventAdminReviewNoteResponse, len(reviews))
	for i := range reviews {
		out[i] = eventreviewdto.EventAdminReviewNoteResponse{
			RevisionNumber: i + 1,
			Notes:          reviews[i].Note,
			AdminName:      reviews[i].Admin.Name,
			CreatedAt:      utils.Wrap(reviews[i].CreatedAt),
		}
	}
	return out
}

func (c *EventController) docs(ctx context.Context, event *threadmodel.Event) []eventdto.EventDocResponse {
	docs := make([]eventdto.EventDocResponse, 0, len(event.Docs))
	for _, doc := range event.Docs {
		url, err := c.eventService.GeneratePresignedAttachmentURL(ctx, doc.ObjectName)
		if err != nil {
			log.Printf("presign error object=%s: %v", doc.ObjectName, err)
			continue
		}
		docs = append(docs, eventdto.EventDocResponse{Name: doc.Name, URL: url})
	}
	return docs
}

func parseInput(ctx *fiber.Ctx) (eventsvciface.EventInput, error) {
	input := eventsvciface.EventInput{
		Title:       ctx.FormValue("title"),
		Description: ctrlshared.FormText(ctx, "description"),
		Location:    ctx.FormValue("location"),
		Type:        ctx.FormValue("type"),
		ClearBanner: ctx.FormValue("clear_banner") == "true",
	}
	input.Banner, _ = ctx.FormFile("banner")
	input.Document, _ = ctx.FormFile("document")
	if form, _ := ctx.MultipartForm(); form != nil {
		for _, raw := range form.Value["faculty_location_ids"] {
			if id, err := strconv.ParseUint(raw, 10, 32); err == nil {
				input.CampusIDs = append(input.CampusIDs, uint(id))
			}
		}
	}
	var err error
	if input.StartTime, err = eventdto.ParseEventTime(ctx.FormValue("start_time")); err != nil {
		return input, err
	}
	input.EndTime, err = eventdto.ParseEventTime(ctx.FormValue("end_time"))
	return input, err
}
