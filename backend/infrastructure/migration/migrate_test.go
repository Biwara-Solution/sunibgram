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
