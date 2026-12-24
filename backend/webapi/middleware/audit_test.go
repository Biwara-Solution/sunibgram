package middleware

import (
	"bytes"
	"log"
	"net/http/httptest"
	"os"
	"strings"
	"testing"

	"github.com/gofiber/fiber/v2"
	"github.com/golang-jwt/jwt/v5"
)

func TestAdminChangesAreWrittenDown(t *testing.T) {
	var out bytes.Buffer
	log.SetOutput(&out)
	defer log.SetOutput(os.Stderr)

	app := fiber.New()
	app.All("/:role/:status", func(c *fiber.Ctx) error {
		c.Locals(LocalClaims, jwt.MapClaims{"user_id": float64(1234567), "role_name": c.Params("role")})
		return c.Next()
	}, AdminOnly(), func(c *fiber.Ctx) error {
		status, _ := c.ParamsInt("status")
		return c.SendStatus(status)
	})
	for _, x := range []struct {
		method, path string
		written      bool
	}{
		{"DELETE", "/admin/200", true},
		{"GET", "/admin/200", false},
		{"DELETE", "/admin/404", false},
		{"DELETE", "/user/200", false},
	} {
		out.Reset()
		if _, err := app.Test(httptest.NewRequest(x.method, x.path, nil)); err != nil {
			t.Fatal(err)
		}
		if got := strings.Contains(out.String(), "AUDIT "+x.method+" "+x.path+" admin_id=1234567 "); got != x.written {
			t.Errorf("%s %s: written %v, log %q", x.method, x.path, got, out.String())
		}
	}
}
