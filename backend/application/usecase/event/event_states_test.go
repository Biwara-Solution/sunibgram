package eventuc_test

import (
	"context"
	"testing"
	"time"

	eventuc "github.com/sunibgram/application/usecase/event"
	threadmodel "github.com/sunibgram/domain/model/thread"
	eventsvciface "github.com/sunibgram/domain/service/event"
	notificationsvciface "github.com/sunibgram/domain/service/notification"
	eventrepo "github.com/sunibgram/infrastructure/repository/event"
	eventreviewrepo "github.com/sunibgram/infrastructure/repository/event_review"
	facultylocationrepo "github.com/sunibgram/infrastructure/repository/faculty_location"
	"github.com/sunibgram/infrastructure/testdb"
)

type noNotices struct {
	notificationsvciface.INotificationService
}

func (noNotices) SendAboutEvent(string, string) error { return nil }

func TestEventStates(t *testing.T) {
	db, c := testdb.Open(t)
	ctx := context.Background()
	must := func(err error) {
		t.Helper()
		if err != nil {
			t.Fatal(err)
		}
	}
	must(db.Exec("INSERT INTO users (user_id, name, user_name, email, password, role_id) SELECT i, 'u'||i, 'u'||i, 'u'||i||'@test', '', (SELECT min(role_id) FROM roles) FROM generate_series(1, 3) i").Error)
	repo := eventrepo.NewEventRepository(db, db, c)
	service := eventuc.NewEventService(repo, eventreviewrepo.NewEventReviewRepository(db), nil, nil, nil, facultylocationrepo.NewFacultyLocationRepository(db, db, c), noNotices{})
	var campus uint
	must(db.Raw("SELECT min(id) FROM faculty_locations").Scan(&campus).Error)
	input := eventsvciface.EventInput{Title: "Movie night", Description: "x", Location: "Hall", StartTime: time.Now().Add(24 * time.Hour), EndTime: time.Now().Add(26 * time.Hour), CampusIDs: []uint{campus}}
	event, err := service.Create(ctx, 1, input)
	must(err)
	is := func(want string) {
		t.Helper()
		if now, err := repo.FindByID(event.ID); err != nil || now.Status != want {
			t.Fatalf("status %v %v, want %s", now, err, want)
		}
	}
	is(threadmodel.EventApproved)
	if _, err := service.Update(ctx, event.ID, 2, input); err == nil {
		t.Error("somebody changed the event of another person")
	}
	if err := service.Approve(event.ID, 3, event.UpdatedAt.UnixMicro()); err == nil {
		t.Error("an event that waits for nothing was approved")
	}
	if err := service.RequestRevision(event.ID, 3, " "); err == nil {
		t.Error("a change was asked for without a reason")
	}

	// The organiser saves an old screen while an admin asks for a change: the admin wins.
	old, err := repo.FindByID(event.ID)
	must(err)
	must(service.RequestRevision(event.ID, 3, "Which hall?"))
	if err := repo.Update(old, threadmodel.EventApproved, nil); err == nil {
		t.Error("an old screen undid the decision of an admin")
	}
	is(threadmodel.EventRevision)
	if _, err := service.Get(ctx, event.ID, 2, false); err == nil {
		t.Error("everybody sees an event that is not approved")
	}
	_, err = service.Update(ctx, event.ID, 1, input)
	must(err)
	is(threadmodel.EventPending)
	read, err := repo.FindByID(event.ID)
	must(err)
	_, err = service.Update(ctx, event.ID, 1, input)
	must(err)
	if err := service.Approve(event.ID, 3, read.UpdatedAt.UnixMicro()); err == nil {
		t.Error("an admin approved a text they did not read")
	}
	read, err = repo.FindByID(event.ID)
	must(err)
	must(service.Approve(event.ID, 3, read.UpdatedAt.UnixMicro()))
	is(threadmodel.EventApproved)
	if err := service.Decline(event.ID, 3, "late"); err == nil {
		t.Error("an approved event was declined")
	}
}
