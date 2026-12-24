package migration_test

import (
	"testing"

	"github.com/sunibgram/infrastructure/migration"
	"github.com/sunibgram/infrastructure/testdb"
)

func TestRunTwiceChangesNothing(t *testing.T) {
	db, _ := testdb.Open(t) // runs the migrations once
	count := func() (tables, roles int64) {
		db.Raw("SELECT count(*) FROM information_schema.tables WHERE table_schema = current_schema()").Scan(&tables)
		db.Raw("SELECT count(*) FROM roles").Scan(&roles)
		return
	}
	tables, roles := count()
	if tables == 0 || roles != 3 {
		t.Fatalf("got %d tables and %d roles", tables, roles)
	}
	migration.Run(db)
	if t2, r2 := count(); t2 != tables || r2 != roles {
		t.Fatalf("second run changed the database: %d/%d tables, %d/%d roles", t2, tables, r2, roles)
	}
}

func TestEveryTableSaysWhatItHolds(t *testing.T) {
	db, _ := testdb.Open(t)
	var silent []string
	db.Raw(`SELECT relname FROM pg_class WHERE relkind = 'r' AND relnamespace = current_schema()::regnamespace
		AND obj_description(oid, 'pg_class') IS NULL`).Scan(&silent)
	if len(silent) > 0 {
		t.Errorf("add COMMENT ON TABLE for %v", silent)
	}
}

func TestSeedingKeepsWhatAdminsChanged(t *testing.T) {
	db, _ := testdb.Open(t)
	db.Exec("DELETE FROM violations WHERE name = 'Spam'")
	db.Exec("UPDATE categories SET name = 'Study' WHERE name = 'Academic'")
	db.Exec("DELETE FROM roles WHERE name = 'lecturer'")
	migration.Run(db)
	var back int64
	db.Raw(`SELECT (SELECT count(*) FROM violations WHERE name = 'Spam') + (SELECT count(*) FROM categories WHERE name = 'Academic')
		+ (SELECT count(*) FROM roles WHERE name = 'lecturer')`).Scan(&back)
	if back != 0 {
		t.Errorf("%d deleted or renamed rows came back", back)
	}
}
