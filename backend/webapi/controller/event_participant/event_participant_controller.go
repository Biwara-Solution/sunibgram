package eventparticipantctrl

import (
	"github.com/gofiber/fiber/v2"

	eventparticipantsvciface "github.com/sunibgram/domain/service/event_participant"
	ctrlshared "github.com/sunibgram/webapi/controller/_shared"
)

type EventParticipantController struct {
	partService eventparticipantsvciface.IEventParticipantService
}

func NewEventParticipantController(partService eventparticipantsvciface.IEventParticipantService) *EventParticipantController {
	return &EventParticipantController{partService: partService}
}

func (c *EventParticipantController) Join(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}
	if err := c.partService.Join(ctx.UserContext(), claims.UserID, ctx.Params("id")); err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}
	return ctx.JSON(fiber.Map{"message": "joined event successfully"})
}

func (c *EventParticipantController) Leave(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}
	if err := c.partService.Leave(claims.UserID, ctx.Params("id")); err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}
	return ctx.JSON(fiber.Map{"message": "left event successfully"})
}
