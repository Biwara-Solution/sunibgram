package feedbackroute

import (
	"github.com/gofiber/fiber/v2"

	feedbackctrl "github.com/sunibgram/webapi/controller/feedback"
	"github.com/sunibgram/webapi/middleware"
)

// Everyone can send feedback. Only admins read it.
func RegisterFeedbackRoutes(api fiber.Router, ctrl *feedbackctrl.FeedbackController, auth fiber.Handler) {
	feedback := api.Group("/feedback", auth)

	feedback.Post("", ctrl.Create)
	feedback.Post("/crash", ctrl.Crash)
	feedback.Get("", middleware.AdminOnly(), ctrl.List)
	feedback.Patch("/:id/status", middleware.AdminOnly(), ctrl.UpdateStatus)
}
