package insightctrl

import (
	"github.com/gofiber/fiber/v2"

	insightsvciface "github.com/sunibgram/domain/service/insight"
	ctrlshared "github.com/sunibgram/webapi/controller/_shared"
	insightdto "github.com/sunibgram/webapi/dto/insight"
)

type InsightController struct {
	insights insightsvciface.IInsightService
}

func NewInsightController(insights insightsvciface.IInsightService) *InsightController {
	return &InsightController{insights: insights}
}

// Summary has the student's own numbers for the last 7, 30 or 90 days.
func (c *InsightController) Summary(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}
	summary, err := c.insights.Summary(ctx.UserContext(), claims.UserID, ctx.QueryInt("days", 30))
	if err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}
	return ctx.JSON(insightdto.ToSummary(summary))
}

func (c *InsightController) Post(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}
	threadID, ok := ctrlshared.ParseIDParam(ctx, "id", "thread")
	if !ok {
		return nil
	}
	post, err := c.insights.Post(ctx.UserContext(), claims.UserID, threadID)
	if err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}
	return ctx.JSON(insightdto.ToPost(post))
}
