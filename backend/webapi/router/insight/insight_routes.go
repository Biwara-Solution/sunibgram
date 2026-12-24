package insightroute

import (
	"github.com/gofiber/fiber/v2"

	insightctrl "github.com/sunibgram/webapi/controller/insight"
)

func RegisterInsightRoutes(api fiber.Router, ctrl *insightctrl.InsightController, auth fiber.Handler) {
	g := api.Group("/insights", auth)
	g.Get("/", ctrl.Summary)
	g.Get("/posts/:id", ctrl.Post)
}
