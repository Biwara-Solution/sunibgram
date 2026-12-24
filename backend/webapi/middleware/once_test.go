package middleware

import (
	"io"
	"net/http/httptest"
	"os"
	"testing"

	"github.com/gofiber/fiber/v2"
	"github.com/golang-jwt/jwt/v5"

	"github.com/sunibgram/infrastructure/cache"
)

func TestTheSameRequestTwiceMakesOnePost(t *testing.T) {
	addr := os.Getenv("TEST_REDIS_ADDR")
	if addr == "" {
		t.Skip("TEST_REDIS_ADDR is not set")
	}
	t.Setenv("REDIS_ADDR", addr)
	c := cache.New()
	_ = c.FlushDB(t.Context())
	made, status := 0, fiber.StatusInternalServerError
	app := fiber.New()
	app.Post("/:user", func(ctx *fiber.Ctx) error {
		ctx.Locals(LocalClaims, jwt.MapClaims{"user_id": ctx.Params("user")})
		return ctx.Next()
	}, Once(c), func(ctx *fiber.Ctx) error {
		made++
		return ctx.Status(status).JSON(fiber.Map{"id": made})
	})
	send := func(user, key string, wantStatus int, want string) {
		t.Helper()
		req := httptest.NewRequest("POST", "/"+user, nil)
		req.Header.Set(onceHeader, key)
		res, err := app.Test(req, 5000)
		if err != nil {
			t.Fatal(err)
		}
		if got, _ := io.ReadAll(res.Body); res.StatusCode != wantStatus || string(got) != want {
			t.Errorf("%s %s: %d %s, want %d %s", user, key, res.StatusCode, got, wantStatus, want)
		}
	}
	const a, b = "aaaaaaaa-aaaa-4aaa-aaaa-aaaaaaaaaaaa", "bbbbbbbb-aaaa-4aaa-aaaa-aaaaaaaaaaaa"
	send("1", a, 500, `{"id":1}`)
	status = fiber.StatusCreated
	send("1", a, 201, `{"id":2}`) // a failed try does not count
	send("1", a, 201, `{"id":2}`)
	send("1", b, 201, `{"id":3}`)
	send("2", a, 201, `{"id":4}`) // the key of somebody else
	send("1", "", 201, `{"id":5}`)
}
