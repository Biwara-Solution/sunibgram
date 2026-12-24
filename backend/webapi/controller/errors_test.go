// Here and not in _shared, because "go test ./..." skips folders that start with an underscore.
package controller_test

import (
	"errors"
	"fmt"
	"io"
	"net/http/httptest"
	"strings"
	"testing"

	"github.com/gofiber/fiber/v2"
	ctrlshared "github.com/sunibgram/webapi/controller/_shared"
	threaddto "github.com/sunibgram/webapi/dto/thread"
)

// People and attackers only ever see texts that were written for the app.
func TestHandleServiceError(t *testing.T) {
	for _, c := range []struct {
		err    error
		status int
		text   string
	}{
		{errors.New("group is full"), 400, "group is full"},
		{errors.New("thread not found"), 404, "thread not found"},
		{errors.New("forbidden: you are banned from this community"), 403, "forbidden: you are banned from this community"},
		{errors.New("not allowed to reply to this thread"), 403, "not allowed to reply to this thread"},
		{errors.New("try again in 5m"), 429, "try again in 5m"},
		{fmt.Errorf("upload failed: %w", errors.New("operation error S3: PutObject, bucket not found")), 500, "internal error"},
		{errors.New("dial tcp 10.0.0.5:5432: refused"), 500, "internal error"},
	} {
		app := fiber.New()
		app.Get("/", func(ctx *fiber.Ctx) error { return ctrlshared.HandleServiceError(ctx, c.err) })
		res, err := app.Test(httptest.NewRequest("GET", "/", nil))
		if err != nil {
			t.Fatal(err)
		}
		body, _ := io.ReadAll(res.Body)
		if want := `{"message":"` + c.text + `"}`; res.StatusCode != c.status || string(body) != want {
			t.Errorf("%v: got %d %s, want %d %s", c.err, res.StatusCode, body, c.status, want)
		}
	}
}

// A form field such as "Posts.100000000.ID" once made the server reserve room for that many posts,
// and one request took all its memory.
func TestFormCannotReserveMemory(t *testing.T) {
	app := fiber.New()
	app.Post("/", func(ctx *fiber.Ctx) error {
		var req threaddto.SeenRequest
		if err := ctx.BodyParser(&req); err != nil {
			return ctx.SendStatus(400)
		}
		return ctx.SendString(fmt.Sprint(len(req.Posts)))
	})
	req := httptest.NewRequest("POST", "/", strings.NewReader("Posts.1000000.ID=1"))
	req.Header.Set("Content-Type", fiber.MIMEApplicationForm)
	res, err := app.Test(req)
	if err != nil {
		t.Fatal(err)
	}
	if res.StatusCode != 400 {
		body, _ := io.ReadAll(res.Body)
		t.Errorf("got %d with room for %s posts, want 400", res.StatusCode, body)
	}
}
