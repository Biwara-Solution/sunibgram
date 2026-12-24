package config

import (
	"strconv"
	"os"
	"testing"

	"github.com/jackc/pgx/v5"
)

// A search must be planned with its word every time, and other queries must not be.
func TestOnlySearchesArePlannedAgain(t *testing.T) {
	dsn := os.Getenv("TEST_DATABASE_URL")
	if dsn == "" {
		t.Skip("TEST_DATABASE_URL is not set")
	}
	conf, err := pgx.ParseConfig(dsn)
	if err != nil {
		t.Fatal(err)
	}
	for name, value := range map[string]string{
		"DB_HOST": conf.Host, "DB_PORT": strconv.Itoa(int(conf.Port)), "DB_USER": conf.User,
		"DB_PASSWORD": conf.Password, "DB_NAME": conf.Database, "DB_SSLMODE": "disable", "DB_MAX_CONNS": "4",
	} {
		t.Setenv(name, value)
	}
	db := NewPostgresRead()
	conn, err := db.DB()
	if err != nil {
		t.Fatal(err)
	}
	defer conn.Close()
	conn.SetMaxOpenConns(1)
	for range 3 {
		var found bool
		if err := db.Raw("SELECT 'coffee' ILIKE ?", "%off%").Scan(&found).Error; err != nil || !found {
			t.Fatalf("search: %v %v", found, err)
		}
		var sum int
		if err := db.Raw("SELECT 1 + CAST(? AS int)", 2).Scan(&sum).Error; err != nil || sum != 3 {
			t.Fatalf("sum: %d %v", sum, err)
		}
	}
	var searches, others int
	db.Raw("SELECT count(*) FROM pg_prepared_statements WHERE statement LIKE 'SELECT ''coffee''%'").Scan(&searches)
	db.Raw("SELECT count(*) FROM pg_prepared_statements WHERE statement LIKE 'SELECT 1 +%'").Scan(&others)
	if searches != 0 || others != 1 {
		t.Errorf("kept plans: %d of searches, want 0; %d of others, want 1", searches, others)
	}
}
