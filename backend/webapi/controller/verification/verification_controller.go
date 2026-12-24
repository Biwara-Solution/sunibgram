package verificationctrl

import (
	"strings"

	"github.com/gofiber/fiber/v2"

	usermodel "github.com/sunibgram/domain/model/user"
	verificationcodemodel "github.com/sunibgram/domain/model/verification_code"
	verificationsvciface "github.com/sunibgram/domain/service/verification"
	ctrlshared "github.com/sunibgram/webapi/controller/_shared"
	authdto "github.com/sunibgram/webapi/dto/auth"
	verificationdto "github.com/sunibgram/webapi/dto/verification"
)

type VerificationController struct {
	verificationService verificationsvciface.IVerificationService
}

func NewVerificationController(verificationService verificationsvciface.IVerificationService) *VerificationController {
	return &VerificationController{
		verificationService: verificationService,
	}
}

func (c *VerificationController) SendCode(ctx *fiber.Ctx) error {
	var req verificationdto.SendVerificationRequest
	if err := ctx.BodyParser(&req); err != nil {
		return ctx.Status(fiber.StatusBadRequest).JSON(authdto.ErrorResponse{Message: "invalid request body"})
	}

	req.Email = usermodel.NormalizeEmail(req.Email)
	req.Type = strings.TrimSpace(strings.ToUpper(req.Type))

	if err := c.verificationService.SendCode(req.Email, verificationcodemodel.VerificationType(req.Type)); err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}

	return ctx.Status(fiber.StatusOK).JSON(fiber.Map{"message": "verification code sent"})
}

func (c *VerificationController) VerifyCode(ctx *fiber.Ctx) error {
	var req verificationdto.VerifyCodeRequest
	if err := ctx.BodyParser(&req); err != nil {
		return ctx.Status(fiber.StatusBadRequest).JSON(authdto.ErrorResponse{Message: "invalid request body"})
	}

	req.Email = usermodel.NormalizeEmail(req.Email)
	req.Code = strings.TrimSpace(req.Code)
	req.Type = strings.TrimSpace(strings.ToUpper(req.Type))

	if err := c.verificationService.VerifyCode(req.Email, req.Code, verificationcodemodel.VerificationType(req.Type)); err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}

	return ctx.Status(fiber.StatusOK).JSON(fiber.Map{"message": "email verified successfully"})
}
