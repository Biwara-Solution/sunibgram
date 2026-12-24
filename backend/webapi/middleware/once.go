package middleware

import (
	"context"
	"fmt"
	"time"

	"github.com/gofiber/fiber/v2"
	"github.com/golang-jwt/jwt/v5"

	"github.com/sunibgram/infrastructure/cache"
)

const (
	onceHeader  = "Idempotency-Key"
	onceWorking = uploadTime + time.Minute // longer than the longest request
	onceKept    = 10 * time.Minute
)

// Once gives a repeated request the answer of the first one. The app sends the same key when it tries
// again, so a post or message is not made twice when only the answer was lost. Put it after Auth.
func Once(c *cache.Cache) fiber.Handler {
	return func(ctx *fiber.Ctx) error {
		sent := ctx.Get(onceHeader)
		claims, _ := ctx.Locals(LocalClaims).(jwt.MapClaims)
		if len(sent) != 36 || claims == nil {
			return ctx.Next()
		}
		key := fmt.Sprintf("once:%v:%s", claims["user_id"], sent)
		first, err := c.SetNX(context.Background(), key, "", onceWorking)
		if err != nil {
			return ctx.Next() // without Redis the app still works
		}
		if !first {
			var answer string
			if err := c.Get(context.Background(), key, &answer); err != nil || answer == "" {
				return ctx.Status(fiber.StatusConflict).JSON(fiber.Map{"message": "this is still being sent"})
			}
			ctx.Type("json")
			return ctx.Status(fiber.StatusCreated).SendString(answer)
		}
		saved := false
		defer func() {
			if !saved { // refused or broken: the next try is a new one
				_ = c.Delete(context.Background(), key)
			}
		}()
		if err := ctx.Next(); err != nil {
			return err
		}
		if ctx.Response().StatusCode() == fiber.StatusCreated {
			saved = c.Set(context.Background(), key, string(ctx.Response().Body()), onceKept) == nil
		}
		return nil
	}
}
