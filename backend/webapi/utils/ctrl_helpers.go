package utils

import (
	"fmt"

	"github.com/gofiber/fiber/v2"
	"github.com/golang-jwt/jwt/v5"

	"github.com/sunibgram/webapi/middleware"
)

type Claims struct {
	UserID   uint
	SID      string
	Username string
	Email    string
	RoleID   uint
	RoleName string
}

func Get(ctx *fiber.Ctx) (Claims, bool) {
	raw, ok := ctx.Locals(middleware.LocalClaims).(jwt.MapClaims)
	if !ok {
		return Claims{}, false
	}

	uid, ok := raw["user_id"].(float64)
	if !ok {
		return Claims{}, false
	}
	rid, ok := raw["role_id"].(float64)
	if !ok {
		return Claims{}, false
	}

	return Claims{
		UserID:   uint(uid),
		SID:      str(raw["sid"]),
		Username: str(raw["username"]),
		Email:    str(raw["email"]),
		RoleID:   uint(rid),
		RoleName: str(raw["role_name"]),
	}, true
}

// Asked names a request in the log: what was asked, its id, and who asked.
func Asked(ctx *fiber.Ctx) string {
	claims, _ := Get(ctx)
	return fmt.Sprintf("%s %s [%s] by person %d", ctx.Method(), ctx.Path(), ctx.GetRespHeader(fiber.HeaderXRequestID), claims.UserID)
}

func str(v any) string {
	s, _ := v.(string)
	return s
}
