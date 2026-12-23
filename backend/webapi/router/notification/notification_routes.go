package notificationroute

import (
	"github.com/gofiber/fiber/v2"

	notificationctrl "github.com/sunibgram/webapi/controller/notification"
)

func RegisterNotificationRoutes(api fiber.Router, notificationCtrl *notificationctrl.NotificationController, auth fiber.Handler) {
	notifications := api.Group("/notifications")
	notifications.Use(auth)
	notifications.Get("", notificationCtrl.GetMine)
	notifications.Get("/new-count", notificationCtrl.CountNew)
	notifications.Post("/read", notificationCtrl.MarkRead)
	notifications.Delete("/:id", notificationCtrl.Delete)
}
