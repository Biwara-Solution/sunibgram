package notificationrepo_test

import (
	"context"
	"fmt"
	"slices"
	"strings"
	"testing"
	"time"

	notificationrepo "github.com/sunibgram/infrastructure/repository/notification"
	"github.com/sunibgram/infrastructure/testdb"
)

func TestActivity(t *testing.T) {
	db, _ := testdb.Open(t)
	repo := notificationrepo.NewNotificationRepository(db, db)
	ctx := context.Background()
	must := func(err error) {
		t.Helper()
		if err != nil {
			t.Fatal(err)
		}
	}
	run := func(statements ...string) {
		t.Helper()
		for _, s := range statements {
			must(db.Exec(s).Error)
		}
	}
	const me = 1
	run("INSERT INTO users (user_id, name, user_name, email, password, role_id) SELECT i, 'u'||i, 'u'||i, 'u'||i||'@test', '', (SELECT min(role_id) FROM roles) FROM generate_series(1, 6) i",
		"INSERT INTO threads (thread_id, user_id, content, created_at) VALUES (10, 1, 'my post', now()), (11, 1, 'other post', now())",
		"INSERT INTO threads (thread_id, user_id, content, parent_id, root_id, created_at) VALUES (12, 2, 'my answer', 10, 10, now())",
		"INSERT INTO communities (community_id, user_id, name) VALUES (7, 1, 'UX')",
		"INSERT INTO community_members (community_id, user_id, role) VALUES (7, 1, 'ADMIN')")
	send := func(kind string, from, ref uint, to ...uint) []uint {
		t.Helper()
		notified, err := repo.Save(kind, from, ref, to)
		must(err)
		return notified
	}
	var since time.Time
	list := func(types ...string) string {
		t.Helper()
		var out []string
		for cursor := ""; ; {
			page, err := repo.List(ctx, me, types, cursor, since, 2)
			must(err)
			for _, n := range page.Items {
				row := fmt.Sprintf("%s:%s+%d", n.Type, n.ActorName, n.Others)
				if n.IsNew {
					row += "*"
				}
				out = append(out, row)
			}
			if cursor = page.NextCursor; cursor == "" {
				return strings.Join(out, " ")
			}
		}
	}
	want := func(when, got, want string) {
		t.Helper()
		if got != want {
			t.Errorf("%s\n got %s\nwant %s", when, got, want)
		}
	}

	must(repo.MarkRead(ctx, me))
	like := func(user, post uint) {
		run(fmt.Sprintf("INSERT INTO likes (user_id, thread_id, created_at) VALUES (%d, %d, clock_timestamp())", user, post), fmt.Sprintf("UPDATE threads SET like_count = like_count + 1 WHERE thread_id = %d", post))
		send("like", user, post, me)
	}
	like(2, 10)
	like(1, 10)
	send("comment", 2, 12, me)
	run("INSERT INTO user_relationships (follower_id, following_id, created_at) VALUES (4, 1, now())")
	send("follow", 4, me, me)
	like(3, 10)
	want("likes of one post are one row, on top", list(), "like:u3+1* follow:u4+0* comment:u2+0*")
	want("a filter", list("follow", "follow_request"), "follow:u4+0*")

	visit, err := repo.List(ctx, me, nil, "", since, 2)
	must(err)
	must(repo.MarkRead(ctx, me))
	since = visit.NewSince
	want("the rows keep their mark during the visit", list(), "like:u3+1* follow:u4+0* comment:u2+0*")
	since = time.Time{}
	want("after reading", list(), "like:u3+1 follow:u4+0 comment:u2+0")
	like(5, 11)
	if n, err := repo.CountNew(ctx, me); err != nil || n != 1 {
		t.Errorf("want 1 new, got %d (%v)", n, err)
	}

	run("DELETE FROM likes WHERE user_id = 3", "UPDATE threads SET like_count = like_count - 1 WHERE thread_id = 10", "DELETE FROM likes WHERE thread_id = 11", "DELETE FROM user_relationships")
	want("an undone like or follow is gone, and the other like stays", list(), "like:u2+0 comment:u2+0")

	run("INSERT INTO community_requests (community_id, user_id, status) VALUES (7, 6, 'PENDING')", "INSERT INTO follow_requests (target_id, requester_id) VALUES (1, 5)")
	send("community_request", 6, 7, me)
	send("follow_request", 5, me, me)
	want("requests", list("follow_request", "community_request"), "follow_request:u5+0* community_request:u6+0*")
	run("UPDATE community_requests SET status = 'APPROVED'", "DELETE FROM follow_requests")
	want("answered requests are gone", list("follow_request", "community_request"), "")

	// A mention in a post I may not open must not show its text.
	run("INSERT INTO user_settings (user_id, is_private) VALUES (6, true)", "INSERT INTO threads (thread_id, user_id, content) VALUES (13, 6, 'secret @u1')")
	send("mention", 6, 13, me)
	want("a mention in a private account", list("mention"), "")

	run("INSERT INTO user_blocks (blocker_id, blocked_id) VALUES (1, 2)")
	want("a blocked person", list(), "")
	run("INSERT INTO notification_user_mutes (user_id, muted_user_id) VALUES (1, 4)", "UPDATE user_settings SET like_notices = false WHERE user_id = 1")
	want("likes are off", list("like"), "")
	for _, got := range [][]uint{send("follow", 2, me, me), send("follow", 4, me, me), send("like", 5, 10, me), send("like", 1, 10, me)} {
		if len(got) != 0 {
			t.Errorf("blocked, muted, likes off and own likes tell nobody, got %v", got)
		}
	}
	if got := send("community_event_invite", 1, 3, 1, 3, 5, 3); !slices.Equal(got, []uint{3, 5}) {
		t.Errorf("want one notice each for 3 and 5, got %v", got)
	}
}
