package scheduler_test

import (
	"context"
	"testing"
	"time"

	"github.com/sunibgram/infrastructure/scheduler"
	"github.com/sunibgram/infrastructure/testdb"
)

// Someone looks at or likes a post while the scores are made: the job must not wait for that post,
// because the two can then block each other. It gets its score a minute later.
func TestFeedScoresDoNotWaitForAPostInUse(t *testing.T) {
	db, _ := testdb.Open(t)
	exec := func(sql string) {
		t.Helper()
		if err := db.Exec(sql).Error; err != nil {
			t.Fatal(err)
		}
	}
	exec("INSERT INTO users (user_id, name, user_name, email, password, role_id) VALUES (1, 'a', 'a', 'a@test', '', (SELECT min(role_id) FROM roles))")
	exec("INSERT INTO threads (thread_id, user_id, content, like_count, created_at) SELECT i, 1, 'x', 4, now() FROM generate_series(1, 3) i")
	run := func(want ...float64) {
		t.Helper()
		ctx, cancel := context.WithTimeout(context.Background(), 3*time.Second)
		defer cancel()
		if err := scheduler.FeedScores(db).Run(ctx); err != nil {
			t.Fatal(err)
		}
		var got []float64
		if err := db.Raw("SELECT feed_score FROM threads ORDER BY thread_id").Scan(&got).Error; err != nil {
			t.Fatal(err)
		}
		for i := range want {
			if got[i] != want[i] {
				t.Fatalf("scores %v, want %v", got, want)
			}
		}
	}

	busy := db.Begin()
	defer busy.Rollback()
	if err := busy.Exec("UPDATE threads SET view_count = view_count + 1 WHERE thread_id = 2").Error; err != nil {
		t.Fatal(err)
	}
	run(4, 0, 4)
	busy.Rollback()
	run(4, 4, 4)
}
