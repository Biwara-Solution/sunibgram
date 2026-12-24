package authroute

import (
	"time"

	"github.com/gofiber/fiber/v2"

	"github.com/sunibgram/infrastructure/cache"
	"github.com/sunibgram/infrastructure/ratelimit"
	authctrl "github.com/sunibgram/webapi/controller/auth"
	"github.com/sunibgram/webapi/middleware"
)

func RegisterAuthRoutes(api fiber.Router, ctrl *authctrl.AuthController, authMW fiber.Handler, c *cache.Cache) {
	authIPRateLimit := middleware.LimitByIP(ratelimit.New(c, "auth_ip", 3000, 5*time.Minute))

	auth := api.Group("/auth")
	auth.Post("/register", authIPRateLimit, ctrl.Register)
	auth.Post("/login", authIPRateLimit, ctrl.Login)
	auth.Post("/refresh", ctrl.Refresh)
	auth.Post("/logout", authMW, ctrl.Logout)
	auth.Put("/change-password", authMW, ctrl.ChangePassword)
	auth.Delete("/account", authMW, ctrl.DeleteAccount)
	auth.Post("/forgot-password", authIPRateLimit, ctrl.ForgotPassword)
	auth.Get("/username-available", authIPRateLimit, ctrl.CheckUsername)
}
