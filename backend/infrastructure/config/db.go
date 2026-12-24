package config

import (
	"fmt"
	"log"
	"os"
	"regexp"
	"strconv"
	"time"

	"gorm.io/driver/postgres"
	"gorm.io/gorm"
	"gorm.io/gorm/logger"
)

var dbPasswordRedactor = regexp.MustCompile(`password=\S+`)

// A page that takes longer than this is already lost, so the query is stopped.
const statementTimeout = 10 * time.Second

// Values are left out of the log: they can hold private messages and emails.
var queryLogger = logger.New(log.New(os.Stderr, "", log.LstdFlags), logger.Config{
	SlowThreshold:             300 * time.Millisecond,
	LogLevel:                  logger.Warn,
	IgnoreRecordNotFoundError: true,
	ParameterizedQueries:      true,
})

// maxConns is the number of database connections one server may use, two thirds of them for
// reading. Postgres allows 100 by default, so all servers together must stay below that.
func maxConns() int {
	if n, err := strconv.Atoi(os.Getenv("DB_MAX_CONNS")); err == nil && n > 0 {
		return n
	}
	return 40
}

func sanitizeDBError(err error) string {
	if err == nil {
		return ""
	}
	return dbPasswordRedactor.ReplaceAllString(err.Error(), "password=REDACTED")
}

func NewPostgresWrite() *gorm.DB {
	return newPostgres("write")
}

func NewPostgresRead() *gorm.DB {
	return newPostgres("read")
}

func newPostgres(role string) *gorm.DB {

	host := os.Getenv("DB_HOST")
	port := os.Getenv("DB_PORT")
	user := os.Getenv("DB_USER")
	pass := os.Getenv("DB_PASSWORD")
	name := os.Getenv("DB_NAME")
	sslmode := os.Getenv("DB_SSLMODE")

	// jit=off: compiling the privacy rules of a list took seconds, running them takes milliseconds.
	// force_custom_plan: a plan that ignores the values reads 136,000 posts for a common search word.
	dsn := fmt.Sprintf(
		"host=%s port=%s user=%s password=%s dbname=%s sslmode=%s statement_timeout=%d idle_in_transaction_session_timeout=30000 jit=off plan_cache_mode=force_custom_plan",
		host, port, user, pass, name, sslmode, statementTimeout.Milliseconds(),
	)

	db, err := gorm.Open(postgres.Open(dsn), &gorm.Config{Logger: queryLogger})
	if err != nil {
		log.Printf("postgres connect failed role=%s: %s", role, sanitizeDBError(err))
		panic("postgres connect failed")
	}

	sqlDB, err := db.DB()
	if err != nil {
		log.Printf("sql.DB handle failed role=%s: %s", role, sanitizeDBError(err))
		panic("sql.DB handle failed")
	}
	conns := maxConns()
	if role == "write" {
		conns = max(conns/3, 2)
	} else {
		conns = max(conns-conns/3, 2)
	}
	sqlDB.SetMaxOpenConns(conns)
	sqlDB.SetMaxIdleConns(conns)
	sqlDB.SetConnMaxLifetime(30 * time.Minute)
	sqlDB.SetConnMaxIdleTime(5 * time.Minute)

	return db
}
