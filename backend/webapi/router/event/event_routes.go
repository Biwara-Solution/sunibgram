package eventroute

import (
	"github.com/gofiber/fiber/v2"

	eventctrl "github.com/sunibgram/webapi/controller/event"
	eventparticipantctrl "github.com/sunibgram/webapi/controller/event_participant"
	eventthreadpinctrl "github.com/sunibgram/webapi/controller/event_thread_pin"
)

func RegisterEventRoutes(
	api fiber.Router,
	eventCtrl *eventctrl.EventController,
	participantCtrl *eventparticipantctrl.EventParticipantController,
	threadPinCtrl *eventthreadpinctrl.EventThreadPinController,
	auth fiber.Handler,
) {
	events := api.Group("/events", auth)
	events.Post("/", eventCtrl.Create)
	events.Get("/", eventCtrl.List)
	events.Get("/admin", eventCtrl.ListForAdmin)
	events.Get("/:id", eventCtrl.Get)
	events.Put("/:id", eventCtrl.Update)
	events.Patch("/:id/approve", eventCtrl.Approve)
	events.Patch("/:id/decline", eventCtrl.Decline)
	events.Patch("/:id/revision", eventCtrl.RequestRevision)
	events.Delete("/:id", eventCtrl.Delete)
	events.Get("/:id/threads", eventCtrl.GetThreads)
	events.Post("/:id/threads/:threadId/pin", threadPinCtrl.Pin)
	events.Delete("/:id/threads/:threadId/unpin", threadPinCtrl.Unpin)
	events.Post("/:id/join", participantCtrl.Join)
	events.Delete("/:id/leave", participantCtrl.Leave)
}
