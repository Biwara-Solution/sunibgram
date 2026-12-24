package verificationroute

import (
	"time"

	"github.com/gofiber/fiber/v2"

	"github.com/sunibgram/infrastructure/cache"
	"github.com/sunibgram/infrastructure/ratelimit"
	verificationctrl "github.com/sunibgram/webapi/controller/verification"
	"github.com/sunibgram/webapi/middleware"
)

func RegisterVerificationRoutes(api fiber.Router, ctrl *verificationctrl.VerificationController, c *cache.Cache) {
	ipRateLimit := middleware.LimitByIP(ratelimit.New(c, "verification_ip", 1000, 10*time.Minute))

	v := api.Group("/verification")
	// Fewer, because all codes of a day come from one mailbox.
	sends := middleware.LimitByIP(ratelimit.New(c, "verification_send_ip", 400, time.Hour))
	v.Post("/send", sends, ctrl.SendCode)
	v.Post("/verify", ipRateLimit, ctrl.VerifyCode)
}
