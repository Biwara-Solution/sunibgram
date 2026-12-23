package middleware

import (
	"github.com/gofiber/fiber/v2"

	"github.com/sunibgram/infrastructure/ratelimit"
)

func TooManyRequests(c *fiber.Ctx, err error) error {
	return c.Status(fiber.StatusTooManyRequests).JSON(fiber.Map{"message": err.Error()})
}

// LimitByIP caps requests from one address. A whole campus can share one address, so the cap
// only stops floods. Limits per account live in the services.
func LimitByIP(limiter *ratelimit.RateLimiter) fiber.Handler {
	return func(c *fiber.Ctx) error {
		if err := limiter.Allow(ClientIP(c)); err != nil {
			return TooManyRequests(c, err)
		}
		return c.Next()
	}
}
