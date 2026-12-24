package communitymemberrepo_test

import (
	"context"
	"reflect"
	"sync"
	"testing"
	"time"

	communitymembermodel "github.com/sunibgram/domain/model/community_member"
	communitymemberrepo "github.com/sunibgram/infrastructure/repository/community_member"
	communityrequestrepo "github.com/sunibgram/infrastructure/repository/community_request"
	"github.com/sunibgram/infrastructure/testdb"
)

const (
	admin  = communitymembermodel.CommunityMemberRoleAdmin
	member = communitymembermodel.CommunityMemberRoleMember
)

func TestMembers(t *testing.T) {
	db, c := testdb.Open(t)
	exec := func(sql string) {
		t.Helper()
		if err := db.Exec(sql).Error; err != nil {
			t.Fatal(err)
		}
	}
	must := func(err error) {
		t.Helper()
		if err != nil {
			t.Fatal(err)
		}
	}
	exec("INSERT INTO users (user_id, name, user_name, email, password, role_id) SELECT i, 'Person '||i, 'u'||i, 'u'||i||'@test', '', 1 FROM generate_series(1,5) i")
	exec("INSERT INTO communities (community_id, user_id, name, visibility, member_count) VALUES (1, 1, 'c', 'PRIVATE', 1)")
	exec("INSERT INTO community_members (community_id, user_id, role, joined_at) VALUES (1, 1, 'ADMIN', now() - interval '1 day')")
	members := communitymemberrepo.NewCommunityMemberRepository(db, db, c)
	requests := communityrequestrepo.NewCommunityRequestRepository(db, db, c)
	join := func(id uint) error {
		return members.Save(&communitymembermodel.CommunityMember{CommunityID: 1, UserID: id, Role: member})
	}

	must(requests.Ask(1, 2))
	if err := requests.Ask(1, 2); err == nil {
		t.Error("asking twice must say that the request is waiting")
	}
	must(join(2))
	if got, err := members.FindMember(1, 2); err != nil || time.Since(got.JoinedAt) > time.Minute {
		t.Errorf("the day someone joined is not saved: %+v %v", got, err)
	}
	if pending, _ := requests.IsPending(1, 2); pending {
		t.Error("the request must be done when the person is in")
	}
	must(members.Delete(1, 2))
	must(requests.Ask(1, 2)) // someone who left can ask again
	must(requests.Decline(1, 2))
	must(requests.Ask(1, 2)) // and so can someone who was declined
	must(join(2))
	must(join(3))
	must(join(4))
	exec("INSERT INTO user_blocks (blocker_id, blocked_id, created_at) VALUES (3, 2, now())")

	list := func(viewer uint, role communitymembermodel.CommunityMemberRole, query string, withBlocked bool, page, limit int) []uint {
		t.Helper()
		people, err := members.FindPeople(context.Background(), 1, viewer, role, query, withBlocked, page, limit)
		must(err)
		ids := []uint{}
		for _, p := range people {
			ids = append(ids, p.UserID)
		}
		return ids
	}
	must(members.UpdateRole(1, 4, admin))
	if got, _ := members.FindMember(1, 4); got.AdminSince == nil || got.AdminSince.Before(got.JoinedAt) {
		t.Errorf("the day someone became an admin is not saved: %+v", got)
	}
	for _, c := range []struct {
		name      string
		got, want []uint
	}{
		{"admins first", list(1, "", "", false, 1, 20), []uint{1, 4, 2, 3}},
		{"second page", list(1, "", "", false, 2, 3), []uint{3}},
		{"admins only", list(1, admin, "", false, 1, 20), []uint{1, 4}},
		{"by name", list(1, "", "u3", false, 1, 20), []uint{3}},
		{"without someone who blocked me", list(2, "", "", false, 1, 20), []uint{1, 4, 2}},
		{"an admin sees everyone", list(2, "", "", true, 1, 20), []uint{1, 4, 2, 3}},
	} {
		if !reflect.DeepEqual(c.got, c.want) {
			t.Errorf("%s: got %v, want %v", c.name, c.got, c.want)
		}
	}

	// Both admins leave at the same moment: one has to stay.
	errs := make([]error, 2)
	var wg sync.WaitGroup
	for i, id := range []uint{1, 4} {
		wg.Add(1)
		go func() { defer wg.Done(); errs[i] = members.Delete(1, id) }()
	}
	wg.Wait()
	if (errs[0] == nil) == (errs[1] == nil) {
		t.Fatalf("exactly one admin can leave, got %v", errs)
	}
	last := list(1, admin, "", true, 1, 20)
	if len(last) != 1 {
		t.Fatalf("admins left: %v", last)
	}
	if err := members.UpdateRole(1, last[0], member); err == nil {
		t.Error("the only admin must not step down")
	}
	must(members.Delete(1, 2))
	must(members.UpdateRole(1, 3, admin))
	must(members.UpdateRole(1, last[0], member))
	if got, _ := members.FindMember(1, last[0]); got.AdminSince != nil {
		t.Error("someone who stepped down is no admin since any day")
	}
}
