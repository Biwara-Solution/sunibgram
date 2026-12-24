package ownfeedroute

import (
	"github.com/gofiber/fiber/v2"

	ownfeedctrl "github.com/sunibgram/webapi/controller/own_feed"
)

func RegisterOwnFeedRoutes(api fiber.Router, ctrl *ownfeedctrl.OwnFeedController, auth fiber.Handler) {
	g := api.Group("/feeds", auth)
	g.Post("/", ctrl.Create)
	g.Get("/", ctrl.List)
	g.Put("/order", ctrl.SetOrder)
	g.Get("/:id", ctrl.Get)
	g.Put("/:id", ctrl.Update)
	g.Delete("/:id", ctrl.Delete)
	g.Get("/:id/threads", ctrl.Posts)
	g.Post("/:id/add", ctrl.Add)
	g.Delete("/:id/add", ctrl.Remove)
}
