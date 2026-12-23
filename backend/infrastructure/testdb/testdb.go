// Package testdb gives tests a real, empty Postgres schema and Redis.
package testdb

import (
	"context"
	"fmt"
	"os"
	"testing"
	"time"

	"gorm.io/driver/postgres"
	"gorm.io/gorm"
	"gorm.io/gorm/logger"

	"github.com/sunibgram/infrastructure/cache"
	"github.com/sunibgram/infrastructure/migration"
)

// Open skips the test unless TEST_DATABASE_URL and TEST_REDIS_ADDR point at servers made for
// testing. Redis is emptied, so never point it at a shared one. Run packages one at a time (-p 1).
func Open(t *testing.T) (*gorm.DB, *cache.Cache) {
	t.Helper()
	dsn, redisAddr := os.Getenv("TEST_DATABASE_URL"), os.Getenv("TEST_REDIS_ADDR")
	if dsn == "" || redisAddr == "" {
		t.Skip("TEST_DATABASE_URL and TEST_REDIS_ADDR are not set")
	}
	quiet := &gorm.Config{Logger: logger.Default.LogMode(logger.Silent)}
	admin, err := gorm.Open(postgres.Open(dsn), quiet)
	if err != nil {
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
	if err := c.FlushDB(context.Background()); err != nil {
		t.Fatal(err)
	}
	return db, c
}
