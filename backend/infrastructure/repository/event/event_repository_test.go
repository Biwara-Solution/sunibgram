package eventrepo

import (
	"context"
	"fmt"
	"strings"
	"testing"
	"time"

	"gorm.io/gorm"

	notificationmodel "github.com/sunibgram/domain/model/notification"
	threadmodel "github.com/sunibgram/domain/model/thread"
	eventparticipantrepo "github.com/sunibgram/infrastructure/repository/event_participant"
	notificationrepo "github.com/sunibgram/infrastructure/repository/notification"
	"github.com/sunibgram/infrastructure/testdb"
)

const (
	organiser = 1
	student   = 2
	blocked   = 3
)

func open(t *testing.T) (*gorm.DB, *eventRepository, func(name, status string, startsIn time.Duration) string) {
	t.Helper()
	db, c := testdb.Open(t)
	for id := 1; id <= 3; id++ {
		must(t, db.Exec("INSERT INTO users (user_id, name, user_name, email, password, role_id) VALUES (?, ?, ?, ?, 'x', 1)",
			id, "u", fmt.Sprintf("u%d", id), fmt.Sprintf("u%d@binus.ac.id", id)))
	}
	must(t, db.Exec("INSERT INTO user_blocks (blocker_id, blocked_id) VALUES (?, ?)", organiser, blocked))
	must(t, db.Exec("INSERT INTO faculty_locations (id, name, region, is_all_regions) VALUES (101, 'All', 'All', true), (102, 'Bandung', 'Bandung', false), (103, 'Malang', 'Malang', false)"))
	repo := NewEventRepository(db, db, c).(*eventRepository)
	return db, repo, func(name, status string, startsIn time.Duration) string {
		t.Helper()
		start := time.Now().Add(startsIn)
		event := &threadmodel.Event{UserID: organiser, Title: name, Type: threadmodel.EventOfficial, Status: status, StartTime: start, EndTime: start.Add(2 * time.Hour)}
		if err := repo.Save(event, []uint{102}); err != nil {
			t.Fatal(err)
		}
		return event.ID
	}
}

func must(t *testing.T, res *gorm.DB) {
	t.Helper()
	if res.Error != nil {
		t.Fatal(res.Error)
	}
}

func names(events []threadmodel.EventItem) string {
	out := make([]string, len(events))
	for i, e := range events {
		out[i] = e.Title
	}
	return strings.Join(out, " ")
}

func TestOnlyApprovedEventsAreOpenToEveryone(t *testing.T) {
	db, repo, add := open(t)
	ctx := context.Background()
	join := eventparticipantrepo.NewEventParticipantRepository(db)
	for _, status := range []string{threadmodel.EventPending, threadmodel.EventRevision, threadmodel.EventDeclined, threadmodel.EventCancelled, threadmodel.EventApproved} {
		id := add(status, status, 48*time.Hour)
		sees := func(viewer uint, isAdmin bool) bool {
			_, err := repo.Find(ctx, id, viewer, isAdmin)
			return err == nil
		}
		if got, want := sees(student, false), status == threadmodel.EventApproved; got != want {
			t.Errorf("%s: a student sees it: %v", status, got)
		}
		if !sees(organiser, false) || !sees(student, true) {
			t.Errorf("%s: hidden from the organiser or an admin", status)
		}
		if sees(blocked, false) {
			t.Errorf("%s: a blocked person sees it", status)
		}
		if err := join.Join(student, id); err != nil {
			t.Fatal(err)
		}
		if got, want := sees(student, false), status == threadmodel.EventApproved || status == threadmodel.EventCancelled; got != want {
			t.Errorf("%s: a person who joined sees it: %v", status, got)
		}
	}
	list := func(viewer uint, f threadmodel.EventFilter) string {
		events, err := repo.List(ctx, viewer, f, 1, 20)
		if err != nil {
			t.Fatal(err)
		}
		return names(events)
	}
	if got := list(student, threadmodel.EventFilter{}); got != "approved" {
		t.Errorf("list: %q", got)
	}
	if got := list(blocked, threadmodel.EventFilter{}); got != "" {
		t.Errorf("list of a blocked person: %q", got)
	}
	if got := list(student, threadmodel.EventFilter{Mine: true}); got != "" {
		t.Errorf("events of someone else: %q", got)
	}
	if got := strings.Fields(list(organiser, threadmodel.EventFilter{Mine: true})); len(got) != 4 {
		t.Errorf("own events: %q", got)
	}
	if got := strings.Fields(list(student, threadmodel.EventFilter{Joined: true})); len(got) != 2 {
		t.Errorf("joined events: %q", got)
	}
}

func TestListOrder(t *testing.T) {
	_, repo, add := open(t)
	add("later", threadmodel.EventApproved, 72*time.Hour)
	add("soon", threadmodel.EventApproved, 24*time.Hour)
	add("now", threadmodel.EventApproved, -time.Hour)
	add("lastweek", threadmodel.EventApproved, -7*24*time.Hour)
	add("yesterday", threadmodel.EventApproved, -24*time.Hour)
	for _, c := range []struct {
		filter threadmodel.EventFilter
		want   string
	}{
		{threadmodel.EventFilter{When: threadmodel.EventsUpcoming}, "soon later"},
		{threadmodel.EventFilter{When: threadmodel.EventsNow}, "now"},
		{threadmodel.EventFilter{When: threadmodel.EventsPast}, "yesterday lastweek"},
		{threadmodel.EventFilter{}, "now soon later yesterday lastweek"},
		{threadmodel.EventFilter{Query: "la%"}, ""},
		{threadmodel.EventFilter{Query: "LAT"}, "later"},
		{threadmodel.EventFilter{When: threadmodel.EventsNow, CampusID: 102}, "now"},
		{threadmodel.EventFilter{When: threadmodel.EventsNow, CampusID: 103}, ""},
	} {
		events, err := repo.List(context.Background(), student, c.filter, 1, 20)
		if err != nil {
			t.Fatal(err)
		}
		if got := names(events); got != c.want {
			t.Errorf("%+v: got %q, want %q", c.filter, got, c.want)
		}
	}
}

func TestJoinCountsEveryoneOnce(t *testing.T) {
	db, repo, add := open(t)
	id := add("a", threadmodel.EventApproved, 48*time.Hour)
	join := eventparticipantrepo.NewEventParticipantRepository(db)
	for _, step := range []struct {
		do   func(uint, string) error
		want int
	}{{join.Join, 1}, {join.Join, 1}, {join.Leave, 0}, {join.Leave, 0}} {
		if err := step.do(student, id); err != nil {
			t.Fatal(err)
		}
		if event, _ := repo.FindByID(id); event.ParticipantCount != step.want {
			t.Errorf("count %d, want %d", event.ParticipantCount, step.want)
		}
	}
}

func TestReview(t *testing.T) {
	_, repo, add := open(t)
	id := add("a", threadmodel.EventPending, 48*time.Hour)
	if ok, err := repo.Review(id, student, threadmodel.EventRevision, "Add a map", threadmodel.EventPending); !ok || err != nil {
		t.Fatal(ok, err)
	}
	if ok, _ := repo.Review(id, student, threadmodel.EventApproved, "", threadmodel.EventPending); ok {
		t.Error("an answered event was answered again")
	}
	event, err := repo.Find(context.Background(), id, organiser, false)
	if err != nil || event.ReviewNote != "Add a map" || event.OrganiserName != "u1" {
		t.Errorf("organiser reads %+v, %v", event, err)
	}
	if event, _ := repo.Find(context.Background(), id, student, true); event.ReviewNote != "" {
		t.Error("the note is for the organiser only")
	}
}

func TestEventNotices(t *testing.T) {
	db, repo, add := open(t)
	ctx := context.Background()
	notices := notificationrepo.NewNotificationRepository(db, db)
	join := eventparticipantrepo.NewEventParticipantRepository(db)
	joinedAgo := func(id string, ago time.Duration) {
		t.Helper()
		if err := join.Join(student, id); err != nil {
			t.Fatal(err)
		}
		must(t, db.Exec("UPDATE event_participants SET joined_at = ? WHERE event_id = ?", time.Now().Add(-ago), id))
	}
	remind := func(want int) {
		t.Helper()
		if got, err := notices.SaveEventReminders(ctx); err != nil || len(got) != want {
			t.Errorf("%d people got a reminder, want %d (%v)", len(got), want, err)
		}
	}
	reads := func(viewer uint, want string) {
		t.Helper()
		page, err := notices.List(ctx, viewer, nil, "", time.Time{}, 20)
		if err != nil {
			t.Fatal(err)
		}
		kinds := make([]string, len(page.Items))
		for i, item := range page.Items {
			kinds[i] = item.Type
			if item.EventID == "" || item.Title == "" || item.EventStart.IsZero() {
				t.Errorf("the notice names no event: %+v", item)
			}
		}
		if got := strings.Join(kinds, " "); got != want {
			t.Errorf("Activity shows %q, want %q", got, want)
		}
	}

	tomorrow := add("tomorrow", threadmodel.EventApproved, 20*time.Hour)
	joinedAgo(tomorrow, 48*time.Hour)
	joinedAgo(add("far", threadmodel.EventApproved, 72*time.Hour), 48*time.Hour)
	joinedAgo(add("just joined", threadmodel.EventApproved, 20*time.Hour), time.Hour)
	remind(1)
	remind(0)
	reads(student, notificationmodel.TypeEventReminder)

	must(t, db.Exec("DELETE FROM notifications"))
	remind(0) // someone who removed the row does not get it again
	must(t, db.Exec("UPDATE events SET start_time = start_time + interval '1 hour' WHERE id = ?", tomorrow))
	remind(1) // the event moved

	if err := repo.Cancel(tomorrow); err != nil {
		t.Fatal(err)
	}
	if got, err := notices.SaveAboutEvent(notificationmodel.TypeEventCancelled, tomorrow); err != nil || len(got) != 1 || got[0] != student {
		t.Errorf("told %v (%v)", got, err)
	}
	reads(student, notificationmodel.TypeEventCancelled)
	reads(organiser, "")

	reviewed := add("reviewed", threadmodel.EventRevision, 72*time.Hour)
	if got, err := notices.SaveAboutEvent(notificationmodel.TypeEventRevision, reviewed); err != nil || len(got) != 1 || got[0] != organiser {
		t.Errorf("told %v (%v)", got, err)
	}
	reads(organiser, notificationmodel.TypeEventRevision)
	must(t, db.Exec("UPDATE events SET status = 'pending' WHERE id = ?", reviewed))
	reads(organiser, "")
}
