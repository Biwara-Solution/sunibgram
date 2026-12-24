package middleware

import (
	"context"
	"net/http/httptest"
	"os"
	"testing"
	"time"

	"github.com/gofiber/fiber/v2"
	"github.com/golang-jwt/jwt/v5"

	"github.com/sunibgram/infrastructure/cache"
	"github.com/sunibgram/infrastructure/testdb"
)

func requestWithSession(t *testing.T, redisAddr, sid string) int {
	t.Helper()
	t.Setenv("JWT_SECRET", "only-for-this-test")
	t.Setenv("REDIS_ADDR", redisAddr)
	c := cache.New()
	Init(c)
	if sid == "active" {
		if err := c.Set(context.Background(), "session:active", uint(7), time.Minute); err != nil {
			t.Fatal(err)
		}
	}
	token, err := jwt.NewWithClaims(jwt.SigningMethodHS256, jwt.MapClaims{
		"user_id": 7, "sid": sid, "kind": claimKindAccess, "type": claimKindAccess, "iss": expectedIssuer,
		"exp": time.Now().Add(time.Minute).Unix(),
	}).SignedString(cachedJWTSecret)
	if err != nil {
		t.Fatal(err)
	}
	app := fiber.New()
	app.Get("/", Auth(), func(c *fiber.Ctx) error { return c.SendStatus(fiber.StatusOK) })
	req := httptest.NewRequest("GET", "/", nil)
	req.Header.Set("Authorization", "Bearer "+token)
	res, err := app.Test(req, 10_000)
	if err != nil {
		t.Fatal(err)
	}
	return res.StatusCode
}

func TestAuthKeepsWorkingWhenRedisIsDown(t *testing.T) {
	if got := requestWithSession(t, "127.0.0.1:1", "any"); got != fiber.StatusOK {
		t.Fatalf("got %d, want 200", got)
	}
}

func TestAuthRefusesSignedOutSession(t *testing.T) {
	testdb.Open(t)
	addr := os.Getenv("TEST_REDIS_ADDR")
	if got := requestWithSession(t, addr, "signed-out"); got != fiber.StatusUnauthorized {
		t.Fatalf("signed out: got %d, want 401", got)
	}
	if got := requestWithSession(t, addr, "active"); got != fiber.StatusOK {
		t.Fatalf("active: got %d, want 200", got)
	}
}
