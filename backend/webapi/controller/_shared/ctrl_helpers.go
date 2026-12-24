package ctrlshared

import (
	"errors"
	"log"
	"strconv"
	"strings"
	"time"

	"github.com/gofiber/fiber/v2"

	authdto "github.com/sunibgram/webapi/dto/auth"
	webapiutils "github.com/sunibgram/webapi/utils"
)

func RequireAuth(ctx *fiber.Ctx) (*webapiutils.Claims, bool) {
	claims, ok := webapiutils.Get(ctx)
	if !ok {
		_ = ctx.Status(fiber.StatusUnauthorized).JSON(authdto.ErrorResponse{Message: "unauthorized"})
		return nil, false
	}
	return &claims, true
}

func ParseIDParam(ctx *fiber.Ctx, paramName string, entityName string) (uint, bool) {
	id, err := strconv.ParseUint(ctx.Params(paramName), 10, 64)
	if err != nil {
		_ = ctx.Status(fiber.StatusBadRequest).JSON(authdto.ErrorResponse{Message: "invalid " + entityName + " id"})
		return 0, false
	}
	return uint(id), true
}

func ParsePagination(ctx *fiber.Ctx) (page int, limit int) {
	page, _ = strconv.Atoi(ctx.Query("page", "1"))
	limit, _ = strconv.Atoi(ctx.Query("limit", "20"))

	if page < 1 {
		page = 1
	}
	if page > 10000 {
		page = 10000
	}
	if limit < 1 {
		limit = 1
	}
	if limit > 100 {
		limit = 100
	}

	return page, limit
}

// unsafeErrorMarkers flag substrings that indicate the error string carries
// infra-layer detail (database driver, Redis, network, panic). Such errors
// must never reach the client — they leak schema, IPs, or stack info. The
// raw message is logged server-side; the client sees a generic message.
var unsafeErrorMarkers = []string{
	"sql:", "gorm", "pq:", "pgx", "redis:", "panic:",
	"connection refused", "no such host", "i/o timeout",
	"syntax error", "duplicate key", "violates", "constraint",
	"ERROR:", "deadlock", "dial tcp", "dial unix",
	"EOF", "broken pipe", "context deadline", "context canceled",
}

// safeErrorMessage returns the text of an error that was written for the app, and
// "internal error" for everything else, which only goes to the log. An error that
// wraps another one (%w) says what broke inside, so it is never written for the app.
func safeErrorMessage(ctx *fiber.Ctx, err error) string {
	msg := err.Error()
	if errors.Unwrap(err) != nil {
		log.Printf("internal error on %s %s [%s]: %s", ctx.Method(), ctx.Path(), ctx.GetRespHeader(fiber.HeaderXRequestID), msg)
		return "internal error"
	}
	lower := strings.ToLower(msg)
	for _, marker := range unsafeErrorMarkers {
		if strings.Contains(lower, strings.ToLower(marker)) {
			log.Printf("internal error on %s %s [%s]: %s", ctx.Method(), ctx.Path(), ctx.GetRespHeader(fiber.HeaderXRequestID), msg)
			return "internal error"
		}
	}
	return msg
}

func HandleServiceError(ctx *fiber.Ctx, err error) error {
	status := fiber.StatusBadRequest
	msg := err.Error()
	switch {
	case strings.HasPrefix(msg, "try again in"):
		status = fiber.StatusTooManyRequests
	case strings.Contains(msg, "forbidden"), msg == "not allowed to reply to this thread", msg == "blocked", msg == "this account is private":
		status = fiber.StatusForbidden
	case strings.Contains(msg, "not found"):
		status = fiber.StatusNotFound
	}
	safe := safeErrorMessage(ctx, err)
	if safe != msg {
		status = fiber.StatusInternalServerError
	}
	return ctx.Status(status).JSON(authdto.ErrorResponse{Message: safe})
}

func BuildMediaURL(objectName string, getURL func(string) string) string {
	if objectName == "" {
		return ""
	}
	return getURL(objectName)
}

func ParseDateField(raw string, fieldName string) (time.Time, error) {
	value := strings.TrimSpace(raw)
	if value == "" {
		return time.Time{}, errors.New(fieldName + " is required")
	}
	parsed, err := time.Parse("2006-01-02", value)
	if err != nil {
		return time.Time{}, errors.New(fieldName + " must use YYYY-MM-DD format")
	}
	return parsed, nil
}

func FormatDate(t time.Time) string {
	if t.IsZero() {
		return ""
	}
	return t.Format("2006-01-02")
}

// FormText reads a text of several lines. A browser sends each line break in a form as two
// characters, and then a text that just fits would count as too long.
func FormText(ctx *fiber.Ctx, name string) string {
	return strings.ReplaceAll(ctx.FormValue(name), "\r\n", "\n")
}
