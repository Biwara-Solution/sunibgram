package sessionrepo_test

import (
	"context"
	"errors"
	"slices"
	"testing"
	"time"

	sessionrepoiface "github.com/sunibgram/domain/repository/session"
	"github.com/sunibgram/infrastructure/cache"
	sessionrepo "github.com/sunibgram/infrastructure/repository/session"
	"github.com/sunibgram/infrastructure/testdb"
)

func TestSessions(t *testing.T) {
	db, c := testdb.Open(t)
	ctx := context.Background()
	must := func(err error) {
		t.Helper()
		if err != nil {
			t.Fatal(err)
		}
	}
	must(db.Exec("INSERT INTO users (user_id, name, user_name, email, password, role_id) SELECT i, 'u'||i, 'u'||i, 'u'||i||'@test', '', (SELECT min(role_id) FROM roles) FROM generate_series(1, 2) i").Error)
	sessions := sessionrepo.NewSessionRepository(db, c)
	is := func(in sessionrepoiface.ISessionRepository, id string, want uint) {
		t.Helper()
		got, err := in.Find(ctx, id)
		if got != want || (want == 0) != errors.Is(err, sessionrepoiface.ErrNone) {
			t.Errorf("%s: person %d (%v), want %d", id, got, err, want)
		}
	}
	for id, person := range map[string]uint{"phone": 1, "laptop": 1, "tablet": 1, "other": 2} {
		must(sessions.Open(ctx, id, person, time.Hour))
		is(sessions, id, person)
	}

	// Redis lost everything, or does not answer: nobody is signed out.
	must(c.FlushDB(ctx))
	is(sessions, "phone", 1)
	t.Setenv("REDIS_ADDR", "127.0.0.1:1")
	noRedis := sessionrepo.NewSessionRepository(db, cache.New())
	is(noRedis, "phone", 1)

	must(sessions.End(ctx, "tablet"))
	is(sessions, "tablet", 0)
	// A request that read the session just before it ended must not bring it back.
	if set, _ := c.SetNX(ctx, "session:tablet", 1, time.Minute); set {
		t.Error("the copy of an ended session came back")
	}
	is(noRedis, "tablet", 0)

	if ended, err := sessions.EndAll(ctx, 1, "phone"); err != nil || !slices.Equal(ended, []string{"laptop"}) {
		t.Errorf("ended %v (%v)", ended, err)
	}
	is(sessions, "laptop", 0)
	is(sessions, "phone", 1)
	is(sessions, "other", 2)

	// Used every day, but 90 days old: the end does not move any more.
	must(db.Exec("UPDATE sessions SET created_at = now() - interval '89 days 23 hours' WHERE id = 'phone'").Error)
	if _, err := sessions.Renew(ctx, "phone", 7*24*time.Hour); err != nil {
		t.Error(err)
	}
	var left float64
	must(db.Raw("SELECT extract(epoch FROM valid_until - now()) / 3600 FROM sessions WHERE id = 'phone'").Scan(&left).Error)
	if left < 0.9 || left > 1.1 {
		t.Errorf("lasts %.1f more hours, want 1", left)
	}
	must(db.Exec("UPDATE sessions SET valid_until = now() - interval '1 minute' WHERE id = 'phone'").Error)
	if _, err := sessions.Renew(ctx, "phone", time.Hour); !errors.Is(err, sessionrepoiface.ErrNone) {
		t.Errorf("an old session was renewed (%v)", err)
	}
	must(sessions.DeleteOld(ctx))
	var rows int
	must(db.Raw("SELECT count(*) FROM sessions").Scan(&rows).Error)
	if rows != 1 {
		t.Errorf("%d sessions left, want 1", rows)
	}
}
