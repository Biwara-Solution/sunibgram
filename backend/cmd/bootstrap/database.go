package bootstrap

import (
	"context"

	"gorm.io/gorm"

	"github.com/sunibgram/infrastructure/cache"
	"github.com/sunibgram/infrastructure/config"
	"github.com/sunibgram/infrastructure/migration"
	"github.com/sunibgram/infrastructure/scheduler"
	"github.com/sunibgram/webapi/middleware"
	webapisocket "github.com/sunibgram/webapi/socket"
)

type Database struct {
	Write *gorm.DB
	Read  *gorm.DB
}

func NewDatabase() *Database {
	write := config.NewPostgresWrite()
	read := config.NewPostgresRead()
	migration.Run(write)
	return &Database{Write: write, Read: read}
}

func NewCache() *cache.Cache {
	c := cache.New()
	middleware.Init(c)
	webapisocket.InitRateLimiter(c)
	return c
}

func StartJobs(ctx context.Context, db *Database, repos *Repositories, svcs *Services, ext *External) {
	scheduler.Start(ctx, db.Write,
		scheduler.FeedScores(db.Write),
		scheduler.ArchiveOldPosts(repos.Thread),
		scheduler.EventReminders(svcs.Notification),
		scheduler.SeenPosts(db.Write),
		scheduler.DeletedAccounts(svcs.Auth),
		scheduler.DeletedFiles(db.Write, ext.Storage),
		scheduler.VerificationCodes(svcs.Verification),
		scheduler.Leaderboard(repos.TrendingUser, repos.TrendingUserSnapshot),
	)
}
