package utils

import (
	"github.com/gofiber/fiber/v2"
	"github.com/golang-jwt/jwt/v5"

	rolemodel "github.com/sunibgram/domain/model/role"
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

func (c Claims) IsAdmin() bool {
	return c.RoleName == rolemodel.RoleAdmin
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

func str(v any) string {
	s, _ := v.(string)
	return s
}
