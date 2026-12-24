package eventparticipantuc_test

import (
	"context"
	"testing"

	eventparticipantuc "github.com/sunibgram/application/usecase/event_participant"
	eventrepo "github.com/sunibgram/infrastructure/repository/event"
	eventparticipantrepo "github.com/sunibgram/infrastructure/repository/event_participant"
	"github.com/sunibgram/infrastructure/testdb"
)

// 1 organises every event. They may open the ones that are not public, so for them only the state
// of the event stands in the way.
func TestJoiningAndLeavingAnEvent(t *testing.T) {
	db, c := testdb.Open(t)
	ctx := context.Background()
	for _, sql := range []string{
		"INSERT INTO users (user_id, name, user_name, email, password, role_id) SELECT i, 'u'||i, 'u'||i, 'u'||i||'@test', '', (SELECT min(role_id) FROM roles) FROM generate_series(1, 3) i",
		`INSERT INTO events (id, user_id, title, status, start_time, end_time) SELECT s, 1, s, s, now() + interval '1 day', now() + interval '2 days'
			FROM unnest(ARRAY['approved', 'pending', 'revision', 'declined', 'cancelled']) s`,
		"INSERT INTO events (id, user_id, title, status, start_time, end_time) VALUES ('finished', 1, 'f', 'approved', now() - interval '2 days', now() - interval '1 day')",
	} {
		if err := db.Exec(sql).Error; err != nil {
			t.Fatal(err)
		}
	}
	service := eventparticipantuc.NewEventParticipantService(eventparticipantrepo.NewEventParticipantRepository(db), eventrepo.NewEventRepository(db, db, c))
	going := func(event string, want int) {
		t.Helper()
		var got struct{ People, Counted int }
		if err := db.Raw("SELECT (SELECT count(*) FROM event_participants WHERE event_id = e.id) AS people, participant_count AS counted FROM events e WHERE id = ?", event).Scan(&got).Error; err != nil {
			t.Fatal(err)
		}
		if got.People != want || got.Counted != want {
			t.Errorf("%s: %d going, counted %d, want %d", event, got.People, got.Counted, want)
		}
	}
	join := func(user uint) {
		t.Helper()
		if err := service.Join(ctx, user, "approved"); err != nil {
			t.Fatal(err)
		}
	}
	leave := func(user uint) {
		t.Helper()
		if err := service.Leave(user, "approved"); err != nil {
			t.Fatal(err)
		}
	}

	join(2)
	join(2)
	join(3)
	going("approved", 2)
	leave(2)
	leave(2)
	going("approved", 1)

	for _, event := range []string{"pending", "revision", "declined", "cancelled", "finished"} {
		if err := service.Join(ctx, 1, event); err == nil {
			t.Errorf("joined a %s event", event)
		}
		going(event, 0)
	}
}
