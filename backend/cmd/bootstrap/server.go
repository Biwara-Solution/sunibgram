package bootstrap

import (
	"context"
	"fmt"
	"log"
	"os"
	"strings"
	"time"

	"github.com/gofiber/fiber/v2"
	"github.com/gofiber/fiber/v2/middleware/compress"
	"github.com/gofiber/fiber/v2/middleware/cors"
	"github.com/gofiber/fiber/v2/middleware/recover"
	"github.com/gofiber/helmet/v2"
	"gorm.io/gorm"

	"github.com/sunibgram/infrastructure/cache"
	"github.com/sunibgram/webapi/middleware"
	"github.com/sunibgram/webapi/router"
	webapisocket "github.com/sunibgram/webapi/socket"
)

func NewServer(ctx context.Context, db *Database, ctrls *Controllers, svcs *Services, ext *External, c *cache.Cache) *fiber.App {
	app := fiber.New(fiber.Config{
		StreamRequestBody:            true, // see middleware.Uploads
		DisablePreParseMultipartForm: true,
		ReadTimeout:                  15 * time.Second,
		WriteTimeout:                 30 * time.Second,
		IdleTimeout:                  60 * time.Second,
	})
	app.Get("/health", health(db, c))
	numbers := middleware.NewNumbers()
	go numbers.Log(ctx, func() string { return cacheAndDatabase(db, c) })
	app.Use(numbers.Count)
	app.Use(recover.New())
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
		AllowHeaders:     "Origin, Content-Type, Accept, Authorization",
		AllowMethods:     "GET, POST, PUT, PATCH, DELETE, OPTIONS",
		AllowCredentials: true,
		MaxAge:           int((2 * time.Hour).Seconds()),
	}))
	app.Use(middleware.Uploads)
	webapisocket.Mount(app, ext.SocketHub, svcs.ChatRoom, c)
	registerRoutes(app, ctrls, c)
	return app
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
// Without Redis the app is slower but works, so that is only reported.
func health(db *Database, c *cache.Cache) fiber.Handler {
	return func(ctx *fiber.Ctx) error {
		wait, cancel := context.WithTimeout(ctx.Context(), 2*time.Second)
		defer cancel()
		status, state := fiber.StatusOK, fiber.Map{"database": "up", "cache": "up"}
		for _, conn := range []*gorm.DB{db.Write, db.Read} {
			if pool, err := conn.DB(); err != nil || pool.PingContext(wait) != nil {
				status, state["database"] = fiber.StatusServiceUnavailable, "down"
			}
		}
		if c.Ping(wait) != nil {
			state["cache"] = "down"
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
	go func() { stopped <- app.Listen(":" + getEnv("PORT", "")) }()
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
