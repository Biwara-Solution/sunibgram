package bootstrap

import (
	"gorm.io/gorm"

	"github.com/sunibgram/infrastructure/cache"
	"github.com/sunibgram/infrastructure/config"
	"github.com/sunibgram/infrastructure/migration"
	sessionrepo "github.com/sunibgram/infrastructure/repository/session"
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

func NewCache(db *Database) *cache.Cache {
	c := cache.New()
	middleware.Init(c, sessionrepo.NewSessionRepository(db.Write, c))
	webapisocket.InitRateLimiter(c)
	return c
}

func Jobs(db *Database, repos *Repositories, svcs *Services, ext *External) []scheduler.Job {
	return []scheduler.Job{
		scheduler.FeedScores(db.Write),
		scheduler.Views(repos.Thread),
		scheduler.ArchiveOldPosts(repos.Thread),
		scheduler.EventReminders(svcs.Notification),
		scheduler.SeenPosts(db.Write),
		scheduler.DeletedAccounts(svcs.Auth),
		scheduler.DeletedFiles(db.Write, ext.Storage),
		scheduler.VerificationCodes(svcs.Verification),
		scheduler.OldNotices(db.Write),
		scheduler.OldSessions(repos.Session),
		scheduler.EmailsAgain(ext.Email),
		// scheduler.Leaderboard is out until its page is back: it saves a row a week for every active student.
	}
}
