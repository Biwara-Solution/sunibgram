package authctrl

import (
	"errors"
	"strconv"
	"strings"
	"time"

	"github.com/gofiber/fiber/v2"

	usermodel "github.com/sunibgram/domain/model/user"
	userprofilemodel "github.com/sunibgram/domain/model/user_profile"
	authsvciface "github.com/sunibgram/domain/service/auth"
	facultysvciface "github.com/sunibgram/domain/service/faculty"
	facultylocationsvciface "github.com/sunibgram/domain/service/faculty_location"
	ctrlshared "github.com/sunibgram/webapi/controller/_shared"
	authdto "github.com/sunibgram/webapi/dto/auth"
	"github.com/sunibgram/webapi/middleware"
)

type AuthController struct {
	authService        authsvciface.IAuthService
	facultyService     facultysvciface.IFacultyService
	facultyLocationSvc facultylocationsvciface.IFacultyLocationService
}

func NewAuthController(authService authsvciface.IAuthService, facultyService facultysvciface.IFacultyService, facultyLocationSvc facultylocationsvciface.IFacultyLocationService) *AuthController {
	return &AuthController{authService: authService, facultyService: facultyService, facultyLocationSvc: facultyLocationSvc}
}

// isSelectableLocation reports whether id is a real campus a user may register
// with (excludes the "All Regions" sentinel). Reads the cached selectable list.
func (c *AuthController) isSelectableLocation(id uint) bool {
	locations, err := c.facultyLocationSvc.List(false)
	if err != nil {
		return false
	}
	for _, loc := range locations {
		if loc.ID == id {
			return true
		}
	}
	return false
}

// CheckUsername is a public availability probe for the signup form (pre-auth).
func (c *AuthController) CheckUsername(ctx *fiber.Ctx) error {
	available, err := c.authService.IsUsernameAvailable(ctx.Query("username"))
	if err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}
	return ctx.Status(fiber.StatusOK).JSON(fiber.Map{"available": available})
}

func (c *AuthController) Register(ctx *fiber.Ctx) error {
	req := authdto.RegisterRequest{
		Name:            ctx.FormValue("name"),
		UserName:        ctx.FormValue("username"),
		Email:           usermodel.NormalizeEmail(ctx.FormValue("email")),
		Password:        ctx.FormValue("password"),
		ConfirmPassword: ctx.FormValue("confirm_password"),
		Gender:          ctx.FormValue("gender"),
		BirthdayDate:    ctx.FormValue("birthday_date"),
	}
	// Birthday is optional. Parse only when provided; a malformed value still errors.
	var birthdayDate time.Time
	if req.BirthdayDate != "" {
		parsed, err := ctrlshared.ParseDateField(req.BirthdayDate, "birthday_date")
		if err != nil {
			return ctrlshared.HandleServiceError(ctx, err)
		}
		birthdayDate = parsed
	}

	raw := ctx.FormValue("faculty_id")
	if raw == "" {
		return ctx.Status(fiber.StatusBadRequest).JSON(authdto.ErrorResponse{Message: "faculty_id is required"})
	}
	fid, err := strconv.ParseUint(raw, 10, 64)
	if err != nil {
		return ctx.Status(fiber.StatusBadRequest).JSON(authdto.ErrorResponse{Message: "invalid faculty_id"})
	}
	v := uint(fid)
	if _, err := c.facultyService.GetByID(v); err != nil {
		return ctx.Status(fiber.StatusBadRequest).JSON(authdto.ErrorResponse{Message: "faculty not found"})
	}
	facultyID := &v

	rawLoc := ctx.FormValue("faculty_location_id")
	if rawLoc == "" {
		return ctx.Status(fiber.StatusBadRequest).JSON(authdto.ErrorResponse{Message: "faculty_location_id is required"})
	}
	lid, err := strconv.ParseUint(rawLoc, 10, 64)
	if err != nil {
		return ctx.Status(fiber.StatusBadRequest).JSON(authdto.ErrorResponse{Message: "invalid faculty_location_id"})
	}
	locID := uint(lid)
	if !c.isSelectableLocation(locID) {
		return ctx.Status(fiber.StatusBadRequest).JSON(authdto.ErrorResponse{Message: "faculty location not found"})
	}

	user := &usermodel.User{
		Name:          req.Name,
		UserName:      req.UserName,
		Email:         req.Email,
		Password:      req.Password,
		TermsAccepted: ctx.FormValue("terms_accepted") == "true",
	}
	profile := &userprofilemodel.UserProfile{
		Gender:       userprofilemodel.ParseGender(req.Gender),
		BirthdayDate: birthdayDate,
	}

	input := authsvciface.RegisterInput{
		User:              user,
		Profile:           profile,
		ConfirmPassword:   req.ConfirmPassword,
		Code:              ctx.FormValue("code"),
		Bio:               ctrlshared.FormText(ctx, "bio"),
		FacultyID:         facultyID,
		FacultyLocationID: &locID,
	}
	if avatar, err := ctx.FormFile("avatar"); err == nil {
		input.Avatar = avatar
	}
	if banner, err := ctx.FormFile("banner"); err == nil {
		input.Banner = banner
	}

	pair, err := c.authService.Register(ctx.UserContext(), input)
	if err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}

	return ctx.Status(fiber.StatusCreated).JSON(authdto.LoginResponse{
		Message:     "user registered successfully",
		AccessToken: pair.AccessToken,
		SID:         pair.SID,
	})
}

func (c *AuthController) ChangePassword(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}

	var req authdto.ChangePasswordRequest
	if err := ctx.BodyParser(&req); err != nil {
		return ctx.Status(fiber.StatusBadRequest).JSON(authdto.ErrorResponse{Message: "invalid request body"})
	}

	if req.NewPassword != req.ConfirmPassword {
		return ctx.Status(fiber.StatusBadRequest).JSON(authdto.ErrorResponse{Message: "new password and confirm password do not match"})
	}

	if err := c.authService.ChangePassword(claims.UserID, claims.Email, req.NewPassword, claims.SID); err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}

	return ctx.Status(fiber.StatusOK).JSON(fiber.Map{"message": "password changed successfully"})
}

func (c *AuthController) ForgotPassword(ctx *fiber.Ctx) error {
	var req authdto.ForgotPasswordRequest
	if err := ctx.BodyParser(&req); err != nil {
		return ctx.Status(fiber.StatusBadRequest).JSON(authdto.ErrorResponse{Message: "invalid request body"})
	}

	if req.NewPassword != req.ConfirmPassword {
		return ctx.Status(fiber.StatusBadRequest).JSON(authdto.ErrorResponse{Message: "new password and confirm password do not match"})
	}

	if err := c.authService.ForgotPassword(usermodel.NormalizeEmail(req.Email), req.Code, req.NewPassword); err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}

	return ctx.Status(fiber.StatusOK).JSON(fiber.Map{"message": "password reset successfully"})
}

func (c *AuthController) Login(ctx *fiber.Ctx) error {
	var req authdto.LoginRequest
	if err := ctx.BodyParser(&req); err != nil {
		return ctx.Status(fiber.StatusBadRequest).JSON(authdto.ErrorResponse{Message: "invalid request body"})
	}

	meta := authsvciface.LoginMeta{
		UserAgent: ctx.Get("User-Agent"),
		IP:        middleware.ClientIP(ctx),
	}

	pair, err := c.authService.Login(usermodel.NormalizeEmail(req.Email), req.Password, meta)
	if err != nil {
		if strings.HasPrefix(err.Error(), "try again in") {
			return middleware.TooManyRequests(ctx, err)
		}
		if errors.Is(err, authsvciface.ErrWrongLogin) {
			return ctx.Status(fiber.StatusUnauthorized).JSON(authdto.ErrorResponse{Message: err.Error()})
		}
		if errors.Is(err, authsvciface.ErrAccountClosed) {
			return ctx.Status(fiber.StatusForbidden).JSON(authdto.ErrorResponse{Message: err.Error()})
		}
		return ctrlshared.HandleServiceError(ctx, err)
	}

	return ctx.Status(fiber.StatusOK).JSON(authdto.LoginResponse{
		Message:     "login successful",
		AccessToken: pair.AccessToken,
		SID:         pair.SID,
		Kept:        pair.Kept,
	})
}

// DeleteAccount hides the account now. A job deletes it later.
func (c *AuthController) DeleteAccount(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}
	var req authdto.DeleteAccountRequest
	if err := ctx.BodyParser(&req); err != nil {
		return ctx.Status(fiber.StatusBadRequest).JSON(authdto.ErrorResponse{Message: "invalid request body"})
	}
	at, err := c.authService.RequestDeletion(ctx.UserContext(), claims.Email, req.Password)
	if err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}
	return ctx.Status(fiber.StatusOK).JSON(fiber.Map{"message": "account deletion started", "delete_after": at})
}

// CloseAccount and ReopenAccount are for admins.
func (c *AuthController) CloseAccount(ctx *fiber.Ctx) error {
	var req authdto.CloseAccountRequest
	if err := ctx.BodyParser(&req); err != nil {
		return ctx.Status(fiber.StatusBadRequest).JSON(authdto.ErrorResponse{Message: "invalid request body"})
	}
	return c.changeAccount(ctx, func(adminID, userID uint) error {
		return c.authService.CloseAccount(ctx.UserContext(), adminID, userID, req.Reason)
	})
}

func (c *AuthController) ReopenAccount(ctx *fiber.Ctx) error {
	return c.changeAccount(ctx, func(_, userID uint) error { return c.authService.ReopenAccount(userID) })
}

func (c *AuthController) changeAccount(ctx *fiber.Ctx, change func(adminID, userID uint) error) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}
	userID, ok := ctrlshared.ParseIDParam(ctx, "id", "user")
	if !ok {
		return nil
	}
	if err := change(claims.UserID, userID); err != nil {
		return ctrlshared.HandleServiceError(ctx, err)
	}
	return ctx.SendStatus(fiber.StatusNoContent)
}

func (c *AuthController) Refresh(ctx *fiber.Ctx) error {
	var req authdto.RefreshRequest
	if err := ctx.BodyParser(&req); err != nil || req.SID == "" {
		return ctx.Status(fiber.StatusBadRequest).JSON(authdto.ErrorResponse{Message: "sid is required"})
	}

	pair, err := c.authService.RefreshToken(ctx.UserContext(), req.SID)
	if err != nil {
		switch {
		case errors.Is(err, authsvciface.ErrSessionRevoked):
			return ctx.Status(fiber.StatusUnauthorized).JSON(authdto.ErrorResponse{Message: err.Error()})
		case errors.Is(err, authsvciface.ErrSessionTransient):
			return ctx.Status(fiber.StatusServiceUnavailable).JSON(authdto.ErrorResponse{Message: err.Error()})
		case errors.Is(err, authsvciface.ErrRefreshRateLimited):
			ctx.Set("Retry-After", "1")
			return ctx.Status(fiber.StatusTooManyRequests).JSON(authdto.ErrorResponse{Message: err.Error()})
		default:
			return ctrlshared.HandleServiceError(ctx, err)
		}
	}

	return ctx.Status(fiber.StatusOK).JSON(authdto.RefreshResponse{
		AccessToken: pair.AccessToken,
		SID:         pair.SID,
	})
}

func (c *AuthController) Logout(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}

	if err := c.authService.Logout(ctx.UserContext(), claims.SID); err != nil {
		return ctx.Status(fiber.StatusInternalServerError).JSON(authdto.ErrorResponse{Message: "internal server error"})
	}

	return ctx.Status(fiber.StatusOK).JSON(fiber.Map{"message": "logged out successfully"})
}
