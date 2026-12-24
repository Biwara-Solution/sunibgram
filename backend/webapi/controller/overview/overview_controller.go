package overviewctrl

import (
	"github.com/gofiber/fiber/v2"

	overviewsvciface "github.com/sunibgram/domain/service/overview"
	ctrlshared "github.com/sunibgram/webapi/controller/_shared"
	overviewdto "github.com/sunibgram/webapi/dto/overview"
)

type OverviewController struct {
	service overviewsvciface.IOverviewService
}

func NewOverviewController(service overviewsvciface.IOverviewService) *OverviewController {
	return &OverviewController{service: service}
}

func (c *OverviewController) Get(ctx *fiber.Ctx) error {
	overview, err := c.service.Get(ctx.UserContext())
	if err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}
	return ctx.JSON(overviewdto.OverviewResponse(overview))
}
