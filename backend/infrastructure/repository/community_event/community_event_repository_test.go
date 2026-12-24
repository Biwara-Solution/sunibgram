package communityeventrepo

import (
	"fmt"
	"slices"
	"testing"
	"time"

	communityeventmodel "github.com/sunibgram/domain/model/community_event"
	"github.com/sunibgram/infrastructure/testdb"
)

func TestInvitedPeopleAndLists(t *testing.T) {
	db, _ := testdb.Open(t)
	run := func(sql string, args ...any) {
		t.Helper()
		if err := db.Exec(sql, args...).Error; err != nil {
			t.Fatal(err)
		}
	}
	for id := 1; id <= 4; id++ {
		run("INSERT INTO users (user_id, name, user_name, email, password, role_id) VALUES (?, 'u', ?, ?, 'x', 1)",
			id, fmt.Sprintf("u%d", id), fmt.Sprintf("u%d@binus.ac.id", id))
	}
	run("INSERT INTO communities (community_id, user_id, name) VALUES (1, 1, 'Chess')")
	repo := NewCommunityEventRepository(db, db)

	ids := map[string]uint{}
	for name, startsIn := range map[string]time.Duration{"later": 72 * time.Hour, "soon": time.Hour, "old": -72 * time.Hour, "just over": -5 * time.Hour} {
		start := time.Now().Add(startsIn)
		event := &communityeventmodel.CommunityEvent{CommunityID: 1, CreatedByUserID: 1, Title: name, StartTime: start, EndTime: start.Add(time.Hour)}
		if err := repo.Save(event); err != nil {
			t.Fatal(err)
		}
		ids[name] = event.ID
	}

	invite := func(want []uint, people ...uint) {
		t.Helper()
		added, err := repo.ReplaceInvitees(ids["soon"], people)
		slices.Sort(added)
		if err != nil || !slices.Equal(added, want) {
			t.Fatalf("invited %v: new are %v, want %v (%v)", people, added, want, err)
		}
	}
	invite([]uint{2, 3}, 2, 3)
	run("INSERT INTO notifications (type, sender_user_id, recipient_user_id, reference_id, created_at) SELECT 'community_event_invite', 1, i, ?, now() FROM generate_series(2, 3) i", ids["soon"])
	invite([]uint{4}, 3, 4)
	var told []uint
	if err := db.Raw("SELECT recipient_user_id FROM notifications").Scan(&told).Error; err != nil || !slices.Equal(told, []uint{3}) {
		t.Errorf("notices of the invitation are at %v, want only 3 (%v)", told, err)
	}
	if in, _ := repo.IsInvitee(ids["soon"], 2); in {
		t.Error("the person who was taken off the list is still invited")
	}

	run("INSERT INTO community_bans (community_id, user_id, banned_by) VALUES (1, 4, 1)")
	if guests, err := repo.FindInvitees(ids["soon"]); err != nil || len(guests) != 1 || guests[0].UserID != 3 {
		t.Errorf("a banned person is still on the guest list: %+v (%v)", guests, err)
	}

	titles := func(viewer uint, isAdmin bool) (out []string) {
		t.Helper()
		events, err := repo.FindVisibleByCommunity(1, viewer, isAdmin, 1, 20)
		if err != nil {
			t.Fatal(err)
		}
		for _, e := range events {
			out = append(out, e.Title)
		}
		return out
	}
	if got := titles(1, true); !slices.Equal(got, []string{"soon", "later", "just over", "old"}) {
		t.Errorf("an admin sees %v", got)
	}
	if got := titles(3, false); !slices.Equal(got, []string{"soon"}) {
		t.Errorf("an invited person sees %v", got)
	}
	invite(nil)
	if got := titles(3, false); got != nil {
		t.Errorf("nobody is invited any more, but one sees %v", got)
	}

	for _, text := range []string{"first", "second", "third"} {
		if err := repo.SaveComment(&communityeventmodel.CommunityEventComment{CommunityEventID: ids["soon"], UserID: 1, Content: text}); err != nil {
			t.Fatal(err)
		}
	}
	comments, err := repo.FindComments(ids["soon"], 1, 2)
	if err != nil || len(comments) != 2 || comments[0].Content != "third" || comments[0].User.UserName != "u1" {
		t.Errorf("the first page is %+v (%v)", comments, err)
	}
	if rest, _ := repo.FindComments(ids["soon"], 2, 2); len(rest) != 1 || rest[0].Content != "first" {
		t.Errorf("the second page is %+v", rest)
	}
}
