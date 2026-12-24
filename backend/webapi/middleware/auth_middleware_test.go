package middleware

import (
	"context"
	"errors"
	"net/http/httptest"
	"os"
	"testing"
	"time"

	"github.com/gofiber/fiber/v2"
	"github.com/golang-jwt/jwt/v5"

	sessionrepoiface "github.com/sunibgram/domain/repository/session"
	"github.com/sunibgram/infrastructure/cache"
	sessionrepo "github.com/sunibgram/infrastructure/repository/session"
	"github.com/sunibgram/infrastructure/testdb"
)

// noDatabase cannot say who is signed in.
type noDatabase struct {
	sessionrepoiface.ISessionRepository
}

func (noDatabase) Find(context.Context, string) (uint, error) { return 0, errors.New("no database") }

func requestWithSession(t *testing.T, redisAddr, sid string, repo func(*cache.Cache) sessionrepoiface.ISessionRepository) int {
	t.Helper()
	t.Setenv("JWT_SECRET", "only-for-this-test")
	t.Setenv("REDIS_ADDR", redisAddr)
	c := cache.New()
	Init(c, repo(c))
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

func TestAuthChecksTheSession(t *testing.T) {
	db, c := testdb.Open(t)
	ctx, addr := context.Background(), os.Getenv("TEST_REDIS_ADDR")
	if err := db.Exec("INSERT INTO users (user_id, name, user_name, email, password, role_id) VALUES (7, 'u7', 'u7', 'u7@test', '', (SELECT min(role_id) FROM roles))").Error; err != nil {
		t.Fatal(err)
	}
	if err := sessionrepo.NewSessionRepository(db, c).Open(ctx, "active", 7, time.Minute); err != nil {
		t.Fatal(err)
	}
	const noRedis = "127.0.0.1:1"
	real := func(c *cache.Cache) sessionrepoiface.ISessionRepository {
		return sessionrepo.NewSessionRepository(db, c)
	}
	broken := func(*cache.Cache) sessionrepoiface.ISessionRepository { return noDatabase{} }
	for _, x := range []struct {
		name, redis, sid string
		repo             func(*cache.Cache) sessionrepoiface.ISessionRepository
		want             int
	}{
		{"signed out", addr, "signed-out", real, fiber.StatusUnauthorized},
		{"no session in the token", addr, "", real, fiber.StatusUnauthorized},
		{"active", addr, "active", real, fiber.StatusOK},
		{"active without Redis", noRedis, "active", real, fiber.StatusOK},
		{"signed out without Redis", noRedis, "signed-out", real, fiber.StatusUnauthorized},
		{"nobody knows", noRedis, "active", broken, fiber.StatusServiceUnavailable},
	} {
		if got := requestWithSession(t, x.redis, x.sid, x.repo); got != x.want {
			t.Errorf("%s: got %d, want %d", x.name, got, x.want)
		}
	}
}
