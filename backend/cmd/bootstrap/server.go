package bootstrap

import (
	"context"
	"errors"
	"fmt"
	"log"
	"os"
	"runtime/debug"
	"strings"
	"time"

	"github.com/gofiber/fiber/v2"
	"github.com/gofiber/fiber/v2/middleware/compress"
	"github.com/gofiber/fiber/v2/middleware/cors"
	"github.com/gofiber/fiber/v2/middleware/helmet"
	"github.com/gofiber/fiber/v2/middleware/recover"
	"github.com/gofiber/fiber/v2/middleware/requestid"
	"github.com/gofiber/fiber/v2/utils"
	"gorm.io/gorm"

	"github.com/sunibgram/application/helper"
	"github.com/sunibgram/infrastructure/cache"
	"github.com/sunibgram/infrastructure/scheduler"
	"github.com/sunibgram/webapi/middleware"
	"github.com/sunibgram/webapi/router"
	webapisocket "github.com/sunibgram/webapi/socket"
)

func NewServer(ctx context.Context, db *Database, ctrls *Controllers, svcs *Services, ext *External, c *cache.Cache, jobs []scheduler.Job) *fiber.App {
	app := fiber.New(fiber.Config{
		ErrorHandler:                 answerError,
		StreamRequestBody:            true, // see middleware.Uploads
		DisablePreParseMultipartForm: true,
		ReadTimeout:                  15 * time.Second,
		WriteTimeout:                 30 * time.Second,
		IdleTimeout:                  60 * time.Second,
	})
	app.Get("/health", health(db, c, ext, jobs))
	app.Use(requestid.New(requestid.Config{Generator: utils.UUIDv4})) // the log of an error has the same id
	numbers := middleware.NewNumbers()
	go numbers.Log(ctx, func() string { return cacheAndDatabase(db, c) })
	app.Use(numbers.Count)
	app.Use(recover.New(recover.Config{EnableStackTrace: true, StackTraceHandler: func(ctx *fiber.Ctx, e any) {
		log.Printf("panic on %s %s [%s]: %v\n%s", ctx.Method(), ctx.Path(), ctx.GetRespHeader(fiber.HeaderXRequestID), e, debug.Stack())
	}}))
	app.Use(helmet.New(helmet.Config{
		ContentSecurityPolicy: "default-src 'self'",
		ReferrerPolicy:        "no-referrer",
		HSTSMaxAge:            31536000,
		HSTSPreloadEnabled:    true,
		XSSProtection:         "0",
		ContentTypeNosniff:    "nosniff",
		XFrameOptions:         "DENY",
	}))
	app.Use(compress.New(compress.Config{
		Level: compress.LevelBestSpeed,
	}))
	app.Use(cors.New(cors.Config{
		AllowOrigins:     corsAllowOrigins(),
		AllowHeaders:     "Origin, Content-Type, Accept, Authorization, Idempotency-Key",
		AllowMethods:     "GET, POST, PUT, PATCH, DELETE, OPTIONS",
		AllowCredentials: true,
		MaxAge:           int((2 * time.Hour).Seconds()),
	}))
	app.Use(middleware.Uploads)
	webapisocket.Mount(app, ext.SocketHub, svcs.ChatRoom, c)
	registerRoutes(app, ctrls, c)
	return app
}

// answerError never shows what broke inside. That goes to the log.
func answerError(ctx *fiber.Ctx, err error) error {
	var known *fiber.Error
	if errors.As(err, &known) {
		return ctx.Status(known.Code).JSON(fiber.Map{"message": known.Message})
	}
	log.Printf("error on %s %s [%s]: %v", ctx.Method(), ctx.Path(), ctx.GetRespHeader(fiber.HeaderXRequestID), err)
	return ctx.Status(fiber.StatusInternalServerError).JSON(fiber.Map{"message": "internal error"})
}

// CheckSettings stops the start for what would otherwise break only when a student needs it.
func CheckSettings() {
	if _, err := helper.ChatMasterKeyFromEnv("CHAT_MASTER_KEY"); err != nil {
		log.Fatalf("messages cannot be read or sent: %v", err)
	}
	for _, name := range []string{"SMTP_HOST", "SMTP_PORT", "SMTP_USERNAME", "SMTP_PASSWORD"} {
		if os.Getenv(name) == "" {
			log.Printf("%s is empty: no email will arrive, so nobody can sign up", name)
		}
	}
}

func corsAllowOrigins() string {
	raw := strings.TrimSpace(os.Getenv("CORS_ALLOW_ORIGINS"))
	if raw == "" {
		log.Fatal("CORS_ALLOW_ORIGINS must be set (comma-separated list of allowed origins)")
	}
	if raw == "*" {
		log.Fatal("CORS_ALLOW_ORIGINS wildcard '*' is incompatible with AllowCredentials")
	}
	return raw
}

// health answers 503 when this server cannot work, so the load balancer sends people elsewhere.
// Without Redis the app is slower but works, so that is only reported, like jobs and emails that are late.
func health(db *Database, c *cache.Cache, ext *External, jobs []scheduler.Job) fiber.Handler {
	started := time.Now()
	return func(ctx *fiber.Ctx) error {
		wait, cancel := context.WithTimeout(ctx.UserContext(), 2*time.Second)
		defer cancel()
		status, state := fiber.StatusOK, fiber.Map{"database": "up", "cache": "up", "jobs": "up", "email": "up"}
		for _, conn := range []*gorm.DB{db.Write, db.Read} {
			if pool, err := conn.DB(); err != nil || pool.PingContext(wait) != nil {
				status, state["database"] = fiber.StatusServiceUnavailable, "down"
			}
		}
		if c.Ping(wait) != nil {
			state["cache"] = "down"
		}
		if late, err := scheduler.Late(wait, db.Read, jobs, time.Since(started), time.Now()); err != nil || len(late) > 0 {
			state["jobs"] = "late"
			log.Printf("health: late jobs %v (%v)", late, err)
		}
		// A few wait now and then. This many means that the mailbox does not take them.
		if waiting, err := ext.Email.Waiting(wait); err != nil || waiting > 50 {
			state["email"] = "late"
		}
		return ctx.Status(status).JSON(state)
	}
}

func cacheAndDatabase(db *Database, c *cache.Cache) string {
	hits, misses := c.TakeStats()
	line := fmt.Sprintf("cache found %d of %d", hits, hits+misses)
	for name, conn := range map[string]*gorm.DB{"read": db.Read, "write": db.Write} {
		if pool, err := conn.DB(); err == nil {
			s := pool.Stats()
			line += fmt.Sprintf("; %s connections %d of %d in use, waited %d times since start", name, s.InUse, s.MaxOpenConnections, s.WaitCount)
		}
	}
	return line
}

func registerRoutes(app *fiber.App, ctrls *Controllers, c *cache.Cache) {
	router.Register(
		app,
		ctrls.Auth,
		ctrls.Role,
		ctrls.User,
		ctrls.Cache,
		ctrls.UserSettings,
		ctrls.UserProfile,
		ctrls.Explore,
		ctrls.Hashtag,
		ctrls.Thread,
		ctrls.Event,
		ctrls.Like,
		ctrls.Bookmark,
		ctrls.BookmarkCollection,
		ctrls.OwnFeed,
		ctrls.Insight,
		ctrls.ThreadPin,
		ctrls.Repost,
		ctrls.Email,
		ctrls.Verification,
		ctrls.Follow,
		ctrls.UserBlock,
		ctrls.NotificationUserMute,
		ctrls.Community,
		ctrls.CommunityMember,
		ctrls.CommunityEvent,
		ctrls.CommunityRequest,
		ctrls.CommunityThread,
		ctrls.CommunityRule,
		ctrls.CommunityThreadPin,
		ctrls.CommunityPin,
		ctrls.EventParticipant,
		ctrls.EventThreadPin,
		ctrls.Category,
		ctrls.Violation,
		ctrls.Report,
		ctrls.Faculty,
		ctrls.FacultyLocation,
		ctrls.Feedback,
		ctrls.ChatRoom,
		ctrls.Chat,
		ctrls.Share,
		ctrls.Notification,
		ctrls.ThreadPoll,
		ctrls.TrendingUser,
		ctrls.TrendingThread,
		ctrls.TrendReport,
		ctrls.Schema,
		ctrls.Overview,
		c,
	)
}

// Serve runs until ctx ends, then lets the requests in progress finish.
func Serve(ctx context.Context, app *fiber.App) error {
	stopped := make(chan error, 1)
	go func() { stopped <- app.Listen(":" + getEnv("PORT", "8080")) }()
	select {
	case err := <-stopped:
		return err
	case <-ctx.Done():
		log.Print("stopping: finishing the requests in progress")
		return app.ShutdownWithTimeout(20 * time.Second)
	}
}

func getEnv(key, fallback string) string {
	if v := os.Getenv(key); v != "" {
		return v
	}
	return fallback
}
