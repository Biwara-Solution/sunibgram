package migration

import (
	"context"
	"database/sql"
	"embed"
	"errors"
	"fmt"
	"io/fs"
	"log"

	"gorm.io/gorm"

	rolemodel "github.com/sunibgram/domain/model/role"
	"github.com/sunibgram/infrastructure/seeder"
)

//go:embed sql/*.sql
var files embed.FS

// Any fixed number works, it only has to be the same on every server.
const lockID = 727411

// Run applies the numbered files in sql/ that this database has not seen, then adds the fixed
// data the app needs. Servers that start together wait for each other. A failure stops the start.
func Run(db *gorm.DB) {
	if err := run(context.Background(), db); err != nil {
		log.Fatalf("migration: %v", err)
	}
}

func run(ctx context.Context, db *gorm.DB) error {
	pool, err := db.DB()
	if err != nil {
		return err
	}
	conn, err := pool.Conn(ctx)
	if err != nil {
		return err
	}
	defer conn.Close()

	if _, err := conn.ExecContext(ctx, "SET statement_timeout = 0"); err != nil {
		return err
	}
	if _, err := conn.ExecContext(ctx, "SELECT pg_advisory_lock($1)", lockID); err != nil {
		return err
	}
	defer func() {
		_, _ = conn.ExecContext(ctx, "SELECT pg_advisory_unlock($1)", lockID)
		_, _ = conn.ExecContext(ctx, "RESET statement_timeout")
	}()

	if err := applyFiles(ctx, conn); err != nil {
		return err
	}
	seed(db)
	return nil
}

func applyFiles(ctx context.Context, conn *sql.Conn) error {
	var tracked, hasTables bool
	if err := conn.QueryRowContext(ctx, "SELECT to_regclass('schema_migrations') IS NOT NULL, to_regclass('threads') IS NOT NULL").
		Scan(&tracked, &hasTables); err != nil {
		return err
	}
	if hasTables && !tracked {
		return errors.New("this database was made by an older version of the app. Nothing was changed. Use an empty database")
	}
	if _, err := conn.ExecContext(ctx, "CREATE TABLE IF NOT EXISTS schema_migrations (name text PRIMARY KEY, applied_at timestamptz NOT NULL DEFAULT now())"); err != nil {
		return err
	}

	names, err := fs.Glob(files, "sql/*.sql") // sorted by name
	if err != nil {
		return err
	}
	for _, name := range names {
		var done bool
		if err := conn.QueryRowContext(ctx, "SELECT EXISTS (SELECT 1 FROM schema_migrations WHERE name = $1)", name).Scan(&done); err != nil {
			return err
		}
		if done {
			continue
		}
		body, err := files.ReadFile(name)
		if err != nil {
			return err
		}
		if err := applyFile(ctx, conn, name, string(body)); err != nil {
			return fmt.Errorf("%s: %w", name, err)
		}
		log.Printf("migration applied: %s", name)
	}
	return nil
}

func applyFile(ctx context.Context, conn *sql.Conn, name, body string) error {
	tx, err := conn.BeginTx(ctx, nil)
	if err != nil {
		return err
	}
	defer tx.Rollback()
	if _, err := tx.ExecContext(ctx, body); err != nil {
		return err
	}
	if _, err := tx.ExecContext(ctx, "INSERT INTO schema_migrations (name) VALUES ($1)", name); err != nil {
		return err
	}
	return tx.Commit()
}

func seed(db *gorm.DB) {
	names := []string{rolemodel.DefaultRoleName, rolemodel.RoleAdmin}
	if db.Take(&rolemodel.Role{}).Error != nil { // a new database
		names = []string{rolemodel.DefaultRoleName, "lecturer", rolemodel.RoleAdmin}
	}
	for _, name := range names {
		db.Where(rolemodel.Role{Name: name}).FirstOrCreate(&rolemodel.Role{}, rolemodel.Role{Name: name})
	}
	seeder.SeedCategory(db)
	seeder.SeedViolation(db)
	seeder.SeedTrendReportReason(db)
	seeder.SeedFaculty(db)
	seeder.SeedFacultyLocation(db)
	seeder.SeedAdmin(db)
	seeder.SeedDev(db) // demo data, only with SEED_DEV=true
}
