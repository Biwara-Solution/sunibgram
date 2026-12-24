package threadrepo

import (
	"time"

	"golang.org/x/sync/singleflight"
	"gorm.io/gorm"

	communitymodel "github.com/sunibgram/domain/model/community"
	usermodel "github.com/sunibgram/domain/model/user"
	threadrepoiface "github.com/sunibgram/domain/repository/thread"
	"github.com/sunibgram/infrastructure/cache"
	infrarepoShared "github.com/sunibgram/infrastructure/repository/_shared"
)

type threadCached struct {
	db    *ThreadDB
	cache *cache.Cache
	ttl   time.Duration
	// build lets one request build a shared list while the others wait for it.
	build singleflight.Group
	// ranking holds one place for each For you feed that is being ranked.
	ranking chan struct{}
}

type ThreadDB struct {
	writeDB *gorm.DB
	readDB  *gorm.DB
}

func NewThreadRepository(writeDB, readDB *gorm.DB, c *cache.Cache) threadrepoiface.IThreadRepository {
	return &threadCached{db: &ThreadDB{writeDB: writeDB, readDB: readDB}, cache: c, ttl: cache.DefaultTTL, ranking: make(chan struct{}, forYouAtOnce)}
}

func ThreadKey(id uint) string { return infrarepoShared.PostKey(id) }

// preloadPost loads what a post shows. The joins pick columns so that a password or an email
// address never reaches memory or the cache.
func preloadPost(db *gorm.DB) *gorm.DB {
	fresh := db.Session(&gorm.Session{NewDB: true})
	return db.
		Joins("User", fresh.Model(&usermodel.User{}).Select("user_id", "name", "user_name")).
		Joins("Community", fresh.Model(&communitymodel.Community{}).Select("community_id", "name", "visibility")).
		Preload("ThreadEvents.Event")
}

// ApplyBlockFilterOnColumn hides people the viewer blocked, muted or is blocked by, and those who leave, for
// queries about users. Queries about posts use ApplyThreadVisibility.
func ApplyBlockFilterOnColumn(db *gorm.DB, userColumn string, requesterID uint) *gorm.DB {
	return db.Where(userColumn+` NOT IN (
		SELECT blocked_id FROM user_blocks WHERE blocker_id = ?
		UNION
		SELECT blocker_id FROM user_blocks WHERE blocked_id = ?)`, requesterID, requesterID).
		Where(userColumn+` NOT IN (
		SELECT muted_user_id FROM notification_user_mutes WHERE user_id = ?)`, requesterID).
		Where(infrarepoShared.NotLeaving(userColumn))
}
