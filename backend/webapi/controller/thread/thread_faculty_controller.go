package threadctrl

import (
	"strconv"

	"github.com/gofiber/fiber/v2"
	"github.com/golang-jwt/jwt/v5"

	threadmodel "github.com/sunibgram/domain/model/thread"
	ctrlshared "github.com/sunibgram/webapi/controller/_shared"
	authdto "github.com/sunibgram/webapi/dto/auth"
	"github.com/sunibgram/webapi/middleware"
)

func (c *ThreadController) GetFacultyThreads(ctx *fiber.Ctx) error {
	claims, ok := ctrlshared.RequireAuth(ctx)
	if !ok {
		return nil
	}

	requesterFacultyID, ok := c.authenticatedFacultyID(ctx, claims.UserID)
	if !ok {
		return ctx.Status(fiber.StatusBadRequest).JSON(authdto.ErrorResponse{Message: "faculty not found"})
	}

	facultyID := requesterFacultyID
	if raw := ctx.Query("faculty_id"); raw != "" {
		id, err := strconv.ParseUint(raw, 10, 64)
		if err != nil || id == 0 {
			return ctx.Status(fiber.StatusBadRequest).JSON(authdto.ErrorResponse{Message: "invalid faculty_id"})
		}
		facultyID = uint(id)
	} else if raw := ctx.Query("facultyId"); raw != "" {
		id, err := strconv.ParseUint(raw, 10, 64)
		if err != nil || id == 0 {
			return ctx.Status(fiber.StatusBadRequest).JSON(authdto.ErrorResponse{Message: "invalid facultyId"})
		}
		facultyID = uint(id)
	}

	if facultyID != requesterFacultyID {
		return ctx.Status(fiber.StatusForbidden).JSON(authdto.ErrorResponse{Message: "forbidden"})
	}

	cursor, limit := ctrlshared.ParseCursor(ctx)
	page, err := c.threadService.List(ctx.UserContext(), claims.UserID, threadmodel.ListFilter{
		FacultyID: facultyID,
		Types:     []threadmodel.ThreadType{threadmodel.ThreadTypePost, threadmodel.ThreadTypeRepost},
	}, cursor, limit)
	return c.posts.SendPage(ctx, claims.UserID, page, err)
}

func (c *ThreadController) authenticatedFacultyID(ctx *fiber.Ctx, userID uint) (uint, bool) {
	rawClaims, _ := ctx.Locals(middleware.LocalClaims).(jwt.MapClaims)
	if id, ok := numericClaim(rawClaims["faculty_id"]); ok && id != 0 {
		return id, true
	}
	if id, ok := numericClaim(rawClaims["facultyId"]); ok && id != 0 {
		return id, true
	}

	profile, err := c.profileService.GetProfile(userID, &userID)
	if err != nil || profile.UserFaculty == nil {
		return 0, false
	}
	return profile.UserFaculty.FacultyID, true
}

func numericClaim(value any) (uint, bool) {
	switch v := value.(type) {
	case float64:
		return uint(v), v > 0
	case int:
		return uint(v), v > 0
	case uint:
		return v, v > 0
	case string:
		id, err := strconv.ParseUint(v, 10, 64)
		return uint(id), err == nil && id > 0
	default:
		return 0, false
	}
}
