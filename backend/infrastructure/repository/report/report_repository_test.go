package reportrepo_test

import (
	"context"
	"fmt"
	"strings"
	"testing"
	"time"

	reportuc "github.com/sunibgram/application/usecase/report"
	reportmodel "github.com/sunibgram/domain/model/report"
	violationmodel "github.com/sunibgram/domain/model/violation"
	notificationsvciface "github.com/sunibgram/domain/service/notification"
	notificationrepo "github.com/sunibgram/infrastructure/repository/notification"
	reportrepo "github.com/sunibgram/infrastructure/repository/report"
	threadrepo "github.com/sunibgram/infrastructure/repository/thread"
	userrepo "github.com/sunibgram/infrastructure/repository/user"
	violationrepo "github.com/sunibgram/infrastructure/repository/violation"
	"github.com/sunibgram/infrastructure/testdb"
)

type removedNotices struct {
	notificationsvciface.INotificationService
	reports chan string
}

func (n removedNotices) SendPostRemoved(reportID string) error {
	n.reports <- reportID
	return nil
}

func TestReports(t *testing.T) {
	db, c := testdb.Open(t)
	must := func(err error) {
		t.Helper()
		if err != nil {
			t.Fatal(err)
		}
	}
	for _, s := range []string{
		"INSERT INTO users (user_id, name, user_name, email, password, role_id) SELECT i, 'u'||i, 'u'||i, 'u'||i||'@test', '', (SELECT min(role_id) FROM roles) FROM generate_series(1, 5) i",
		"INSERT INTO threads (thread_id, user_id, content) VALUES (10, 1, 'question'), (20, 3, 'fine post')",
		"INSERT INTO threads (thread_id, user_id, content, parent_id, root_id) VALUES (11, 2, 'buy this', 10, 10)",
	} {
		must(db.Exec(s).Error)
	}
	notices := removedNotices{reports: make(chan string, 1)}
	service := reportuc.NewReportService(reportrepo.NewReportRepository(db, db), violationrepo.NewViolationRepository(db, db),
		userrepo.NewUserRepository(db, db, c), threadrepo.NewThreadRepository(db, db, c), notices)
	var spam violationmodel.Violation
	must(db.First(&spam, "name = 'Spam'").Error)
	id := func(n uint) *uint { return &n }
	must(service.Create(4, nil, id(11), spam.ID, "same link"))
	must(service.Create(5, nil, id(11), spam.ID, ""))
	must(service.Create(5, nil, id(11), spam.ID, "again, does not count"))
	must(service.Create(4, id(2), nil, spam.ID, ""))
	must(service.Create(4, id(2), nil, spam.ID, "again, does not count"))
	must(service.Create(4, nil, id(20), spam.ID, ""))

	list := func(status, query string) string {
		t.Helper()
		items, total, err := service.List(status, query, 1, 10)
		must(err)
		out := fmt.Sprintf("%d:", total)
		for _, r := range items {
			out += fmt.Sprintf(" %s/%s/%s/%s", r.About, r.PersonName, r.ReporterName, r.Status)
		}
		return out
	}
	want := func(when, got, want string) {
		t.Helper()
		if got != want {
			t.Errorf("%s\n got %s\nwant %s", when, got, want)
		}
	}
	want("oldest first", list("", ""), "4: reply/u2/u4/pending reply/u2/u5/pending person/u2/u4/pending post/u3/u4/pending")
	want("search in the text", list("", "buy"), "2: reply/u2/u4/pending reply/u2/u5/pending")

	items, _, err := service.List("", "", 1, 10)
	must(err)
	first, aboutPost := items[0].ID, items[3].ID
	detail, err := service.Get(first)
	must(err)
	if detail.OtherReports != 2 || detail.SamePost != 1 || detail.Post == nil || detail.Parent == nil || detail.Parent.Content != "question" {
		t.Errorf("wrong detail: %+v", detail)
	}

	must(service.SetStatus(aboutPost, 1, reportmodel.ReportStatusRejected))
	if err := service.SetStatus(aboutPost, 1, reportmodel.ReportStatusResolved); err == nil {
		t.Error("a closed report was answered again")
	}
	must(service.Create(4, nil, id(20), spam.ID, "a new one"))
	if err := service.SetStatus(aboutPost, 1, reportmodel.ReportStatusPending); err == nil || !strings.Contains(err.Error(), "already has an open report") {
		t.Errorf("opened again beside a newer one: %v", err)
	}
	must(db.Exec("DELETE FROM reports WHERE explanation = 'a new one'").Error)
	if err := service.RemovePost(context.Background(), aboutPost, 1); err == nil {
		t.Error("a closed report removed the post")
	}
	want("closed ones are last", list("", ""), "4: reply/u2/u4/pending reply/u2/u5/pending person/u2/u4/pending post/u3/u4/rejected")
	must(service.SetStatus(aboutPost, 1, reportmodel.ReportStatusPending)) // undo

	must(service.RemovePost(context.Background(), first, 1))
	want("both reports of the post are solved, and still say what it was", list("resolved", "buy"), "2: reply/u2/u5/resolved reply/u2/u4/resolved")
	want("other reports wait", list("pending", ""), "2: person/u2/u4/pending post/u3/u4/pending")
	if detail, err = service.Get(first); err != nil || detail.Post != nil || detail.PostText != "buy this" || detail.ClosedByName != "u1" {
		t.Errorf("wrong closed report: %+v (%v)", detail, err)
	}
	var left int64
	db.Raw("SELECT count(*) FROM threads WHERE thread_id = 11").Scan(&left)
	if left != 0 {
		t.Error("the post is still there")
	}

	notifications := notificationrepo.NewNotificationRepository(db, db)
	notified, err := notifications.SavePostRemoved(<-notices.reports)
	must(err)
	page, err := notifications.List(context.Background(), 2, nil, "", time.Time{}, 5)
	must(err)
	if len(notified) != 1 || notified[0] != 2 || len(page.Items) != 1 || page.Items[0].Text != "buy this" || page.Items[0].Title != "Spam" || page.Items[0].ActorName != "u2" {
		t.Errorf("wrong notice for the author: %v %+v", notified, page.Items)
	}
}
