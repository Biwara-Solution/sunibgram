package threadpinrepo_test

import (
	"testing"

	threadpinrepo "github.com/sunibgram/infrastructure/repository/thread_pin"
	"github.com/sunibgram/infrastructure/testdb"
)

func TestPinningAnotherPostReplacesTheFirst(t *testing.T) {
	db, _ := testdb.Open(t)
	run := func(sql string) {
		t.Helper()
		if err := db.Exec(sql).Error; err != nil {
			t.Fatal(err)
		}
	}
	run("INSERT INTO roles (role_id, name) VALUES (1, 'user') ON CONFLICT DO NOTHING")
	run("INSERT INTO users (user_id, name, user_name, email, password, role_id) VALUES (1, 'A', 'a', 'a@binus.ac.id', 'x', 1)")
	run("INSERT INTO threads (thread_id, user_id, type, content) VALUES (1, 1, 'POST', 'one'), (2, 1, 'POST', 'two')")

	repo := threadpinrepo.NewThreadPinRepository(db, db)
	expect := func(step string, want uint, err error) {
		t.Helper()
		if err != nil {
			t.Fatal(step, err)
		}
		if got, err := repo.PinnedBy(1); err != nil || got != want {
			t.Fatalf("%s: pinned %d, want %d (%v)", step, got, want, err)
		}
	}
	expect("nothing yet", 0, nil)
	expect("first", 1, repo.Pin(1, 1))
	expect("second", 2, repo.Pin(1, 2))
	expect("again", 2, repo.Pin(1, 2))
	expect("unpin the old one", 2, repo.Unpin(1, 1))
	expect("unpin", 0, repo.Unpin(1, 2))
}
