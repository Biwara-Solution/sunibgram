// Package testdb gives tests a real, empty Postgres schema and Redis.
package testdb

import (
	"context"
	"fmt"
	"os"
	"testing"
	"time"

	"github.com/redis/go-redis/v9"
	"gorm.io/driver/postgres"
	"gorm.io/gorm"
	"gorm.io/gorm/logger"

	"github.com/sunibgram/infrastructure/cache"
	"github.com/sunibgram/infrastructure/migration"
)

const marker = "testdb"

// Open skips the test unless TEST_DATABASE_URL and TEST_REDIS_ADDR point at servers made for
// testing. Redis is emptied, so one that holds anything else is refused. Packages wait for each other.
func Open(t *testing.T) (*gorm.DB, *cache.Cache) {
	t.Helper()
	dsn, redisAddr := os.Getenv("TEST_DATABASE_URL"), os.Getenv("TEST_REDIS_ADDR")
	if dsn == "" || redisAddr == "" {
		if os.Getenv("CI") != "" {
			t.Fatal("the checks on GitHub must have a test database")
		}
		t.Skip("TEST_DATABASE_URL and TEST_REDIS_ADDR are not set")
	}
	quiet := &gorm.Config{Logger: logger.Default.LogMode(logger.Silent)}
	admin, err := gorm.Open(postgres.Open(dsn), quiet)
	if err != nil {
		t.Fatal(err)
	}
	if conn, err := admin.DB(); err != nil {
		t.Fatal(err)
	} else {
		conn.SetMaxOpenConns(1) // the lock belongs to this one
	}
	if err := admin.Exec("SELECT pg_advisory_lock(hashtext('testdb'))").Error; err != nil {
		t.Fatal(err)
	}
	if err := admin.Exec("CREATE EXTENSION IF NOT EXISTS pg_trgm").Error; err != nil {
		t.Fatal(err)
	}
	schema := fmt.Sprintf("test_%d", time.Now().UnixNano())
	if err := admin.Exec("CREATE SCHEMA " + schema).Error; err != nil {
		t.Fatal(err)
	}
	db, err := gorm.Open(postgres.Open(dsn+" search_path="+schema+",public"), quiet)
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() {
		if conn, err := db.DB(); err == nil {
			conn.Close()
		}
		admin.Exec("DROP SCHEMA " + schema + " CASCADE")
		if conn, err := admin.DB(); err == nil {
			conn.Close()
		}
	})
	migration.Run(db)

	t.Setenv("REDIS_ADDR", redisAddr)
	c := cache.New()
	ctx := context.Background()
	raw := redis.NewClient(&redis.Options{Addr: redisAddr, Password: os.Getenv("REDIS_PASSWORD")})
	defer raw.Close()
	size, err := raw.DBSize(ctx).Result()
	if err != nil {
		t.Fatal(err)
	}
	if ours, _ := c.Exists(ctx, marker); size > 0 && !ours {
		t.Fatal("TEST_REDIS_ADDR holds data that is not from a test, and the tests empty it: use an empty Redis")
	}
	if err := c.FlushDB(ctx); err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() { _ = c.FlushDB(context.Background()) })
	if err := c.Set(ctx, marker, 1, 0); err != nil {
		t.Fatal(err)
	}
	return db, c
}
