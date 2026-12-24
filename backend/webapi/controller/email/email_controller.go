package emailctrl

import (
	"strings"

	"github.com/gofiber/fiber/v2"

	emailsvciface "github.com/sunibgram/domain/service/email"
	authdto "github.com/sunibgram/webapi/dto/auth"
	emaildto "github.com/sunibgram/webapi/dto/email"
)

type EmailController struct {
	emailService emailsvciface.IEmailService
}

func NewEmailController(emailService emailsvciface.IEmailService) *EmailController {
	return &EmailController{emailService: emailService}
}

func (c *EmailController) Send(ctx *fiber.Ctx) error {
	var req emaildto.SendEmailRequest
	if err := ctx.BodyParser(&req); err != nil {
		return ctx.Status(fiber.StatusBadRequest).JSON(authdto.ErrorResponse{Message: "invalid request body"})
	}

	req.To = strings.TrimSpace(req.To)
	req.Subject = strings.TrimSpace(req.Subject)

	if req.To == "" {
		return ctx.Status(fiber.StatusBadRequest).JSON(authdto.ErrorResponse{Message: "to is required"})
	}
	if req.Subject == "" {
		return ctx.Status(fiber.StatusBadRequest).JSON(authdto.ErrorResponse{Message: "subject is required"})
	}
	if strings.TrimSpace(req.Body) == "" {
		return ctx.Status(fiber.StatusBadRequest).JSON(authdto.ErrorResponse{Message: "body is required"})
	}
	if strings.ContainsAny(req.To, "\r\n") || strings.ContainsAny(req.Subject, "\r\n") {
		return ctx.Status(fiber.StatusBadRequest).JSON(authdto.ErrorResponse{Message: "invalid characters in headers"})
	}

	if err := c.emailService.QueueMail(ctx.UserContext(), req.To, req.Subject, req.Body); err != nil {
		return ctx.Status(fiber.StatusInternalServerError).JSON(authdto.ErrorResponse{Message: "internal server error"})
	}

	return ctx.Status(fiber.StatusAccepted).JSON(fiber.Map{"message": "email queued"})
}
