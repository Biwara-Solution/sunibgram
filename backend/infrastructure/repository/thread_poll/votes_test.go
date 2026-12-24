package threadpollrepo

import (
	"sync"
	"testing"

	"github.com/sunibgram/infrastructure/testdb"
)

// Quick changes of one vote at the same moment must leave one vote.
func TestVoteCountsOnce(t *testing.T) {
	db, c := testdb.Open(t)
	for _, sql := range []string{
		"INSERT INTO users (user_id, name, user_name, email, password, role_id) SELECT i, 'u'||i, 'u'||i, 'u'||i||'@test', '', (SELECT min(role_id) FROM roles) FROM generate_series(1, 6) i",
		"INSERT INTO threads (thread_id, user_id, content) VALUES (1, 1, 'x')",
		"INSERT INTO thread_polls (poll_id, thread_id, question, ends_at) VALUES (1, 1, '?', now() + interval '1 day')",
		"INSERT INTO thread_poll_options (option_id, poll_id, label, position) VALUES (1, 1, 'a', 0), (2, 1, 'b', 1), (3, 1, 'c', 2)",
	} {
		if err := db.Exec(sql).Error; err != nil {
			t.Fatal(err)
		}
	}
	repo := NewThreadPollRepository(db, db, c)
	var wg sync.WaitGroup
	for voter := uint(2); voter <= 6; voter++ {
		for option := uint(1); option <= 3; option++ {
			wg.Add(1)
			go func() {
				defer wg.Done()
				if err := repo.CastVote(1, 1, option, voter); err != nil {
					t.Error(err)
				}
			}()
		}
	}
	wg.Wait()
	var wrong, total int
	db.Raw("SELECT count(*) FROM thread_poll_options o WHERE vote_count <> (SELECT count(*) FROM thread_poll_votes v WHERE v.option_id = o.option_id)").Scan(&wrong)
	db.Raw("SELECT total_votes FROM thread_polls").Scan(&total)
	if wrong != 0 || total != 5 {
		t.Errorf("%d choices have a wrong count, %d votes in all, want 5", wrong, total)
	}
}
