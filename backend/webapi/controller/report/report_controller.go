package reportctrl

import (
	"log"

	"github.com/gofiber/fiber/v2"
	"github.com/google/uuid"

	reportmodel "github.com/sunibgram/domain/model/report"
	threadmodel "github.com/sunibgram/domain/model/thread"
	reportsvciface "github.com/sunibgram/domain/service/report"
	ctrlshared "github.com/sunibgram/webapi/controller/_shared"
	categoryctrl "github.com/sunibgram/webapi/controller/category"
	utils "github.com/sunibgram/webapi/dto/_shared"
	authdto "github.com/sunibgram/webapi/dto/auth"
	reportdto "github.com/sunibgram/webapi/dto/report"
	threaddto "github.com/sunibgram/webapi/dto/thread"
	"github.com/sunibgram/webapi/middleware"
)

type ReportController struct {
	reportService reportsvciface.IReportService
	posts         ctrlshared.Posts
}

func NewReportController(reportService reportsvciface.IReportService, posts ctrlshared.Posts) *ReportController {
	return &ReportController{reportService: reportService, posts: posts}
}

func (c *ReportController) Create(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}

	var req reportdto.CreateReportRequest
	if err := ctx.BodyParser(&req); err != nil {
		return ctx.Status(fiber.StatusBadRequest).JSON(authdto.ErrorResponse{Message: "invalid request body"})
	}
	violationID, err := uuid.Parse(req.ViolationID)
	if err != nil {
		return ctx.Status(fiber.StatusBadRequest).JSON(authdto.ErrorResponse{Message: "invalid violation id"})
	}
	if err := c.reportService.Create(claims.UserID, req.ReportedUserID, req.ReportedPostID, violationID, req.Explanation); err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}
	return ctx.Status(fiber.StatusCreated).JSON(fiber.Map{"message": "report submitted successfully"})
}

func (c *ReportController) List(ctx *fiber.Ctx) error {
	page, limit := ctrlshared.ParsePagination(ctx)
	reports, total, err := c.reportService.List(ctx.Query("status"), ctx.Query("q"), page, limit)
	if err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}
	data := make([]reportdto.ReportResponse, len(reports))
	for i := range reports {
		data[i] = c.toResponse(&reports[i])
	}
	return ctx.JSON(reportdto.PaginatedReportResponse{Data: data, Meta: threaddto.FeedMeta{Total: total, Page: page, Limit: limit}})
}

func (c *ReportController) GetByID(ctx *fiber.Ctx) error {
	id, ok := categoryctrl.ParseUUIDParam(ctx, "id", "report")
	if !ok {
		return nil
	}
	report, err := c.reportService.Get(id)
	if err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}
	res := reportdto.ReportDetailResponse{
		ReportResponse: c.toResponse(&report.Item),
		OtherReports:   report.OtherReports,
		SamePost:       report.SamePost,
	}
	if report.Post != nil {
		if posts := c.posts.Items([]threadmodel.Thread{*report.Post}, []*threadmodel.Thread{report.Parent}, 0); len(posts) > 0 {
			res.Post = &posts[0]
		}
	}
	return ctx.JSON(res)
}

func (c *ReportController) UpdateStatus(ctx *fiber.Ctx) error {
	var req reportdto.UpdateReportStatusRequest
	if err := ctx.BodyParser(&req); err != nil {
		return ctx.Status(fiber.StatusBadRequest).JSON(authdto.ErrorResponse{Message: "invalid request body"})
	}
	return c.answer(ctx, "report_"+req.Status, func(id uuid.UUID, adminID uint) error {
		return c.reportService.SetStatus(id, adminID, req.Status)
	})
}

func (c *ReportController) RemovePost(ctx *fiber.Ctx) error {
	return c.answer(ctx, "report_remove_post", func(id uuid.UUID, adminID uint) error {
		return c.reportService.RemovePost(ctx.UserContext(), id, adminID)
	})
}

func (c *ReportController) answer(ctx *fiber.Ctx, action string, save func(id uuid.UUID, adminID uint) error) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}
	id, ok := categoryctrl.ParseUUIDParam(ctx, "id", "report")
	if !ok {
		return nil
	}
	if err := save(id, claims.UserID); err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}
	log.Printf("AUDIT %s admin_id=%d report_id=%s ip=%s", action, claims.UserID, id, middleware.ClientIP(ctx))
	return ctx.JSON(fiber.Map{"message": "report answered successfully"})
}

func (c *ReportController) toResponse(r *reportmodel.Item) reportdto.ReportResponse {
	res := reportdto.ReportResponse{
		ID:          r.ID.String(),
		About:       r.About,
		Status:      r.Status,
		Type:        r.ViolationName,
		PostID:      r.ReportedPostID,
		Text:        r.PostText,
		HasMedia:    r.HasMedia,
		Reporter:    reportdto.PersonResponse{UserID: r.ReporterID, Username: r.ReporterName},
		Explanation: r.Explanation,
		CreatedAt:   utils.Wrap(r.CreatedAt),
		ClosedBy:    r.ClosedByName,
	}
	if r.ReportedUserID != nil {
		res.Person = &reportdto.PersonResponse{
			UserID: *r.ReportedUserID, Username: r.PersonName,
			AvatarURL: ctrlshared.BuildMediaURL(r.PersonAvatar, c.posts.Profiles.GetURL),
		}
	}
	if r.ClosedAt != nil {
		at := utils.Wrap(*r.ClosedAt)
		res.ClosedAt = &at
	}
	return res
}
