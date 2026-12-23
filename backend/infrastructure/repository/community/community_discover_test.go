package communityrepo_test

import (
	"fmt"
	"reflect"
	"testing"

	communityrepo "github.com/sunibgram/infrastructure/repository/community"
	"github.com/sunibgram/infrastructure/testdb"
)

func TestDiscoverPagesByNameLargestFirst(t *testing.T) {
	db, c := testdb.Open(t)
	exec := func(sql string, args ...any) {
		t.Helper()
		if err := db.Exec(sql, args...).Error; err != nil {
			t.Fatal(err)
		}
	}
	for id := 1; id <= 7; id++ {
		exec("INSERT INTO users (user_id, name, user_name, email, password, role_id) VALUES (?, 'x', ?, ?, 'x', 1)", id, fmt.Sprintf("u%d", id), fmt.Sprintf("u%d@binus.ac.id", id))
		exec("INSERT INTO user_stats (user_id, follower_count) VALUES (?, ?)", id, id)
	}
	for id, name := range []string{"", "Chess", "100% Futsal", "futsal night", "Photography"} {
		if id > 0 {
			exec("INSERT INTO communities (community_id, user_id, name, member_count) VALUES (?, 1, ?, ?)", id, name, id*10)
		}
	}
	for id := 1; id <= 7; id++ {
		exec("INSERT INTO community_members (community_id, user_id, joined_at) VALUES (3, ?, now())", id)
	}
	repo := communityrepo.NewCommunityRepository(db, db, c)
	names := func(query string, page, limit int) []string {
		t.Helper()
		found, err := repo.FindDiscover(query, nil, page, limit)
		if err != nil {
			t.Fatal(err)
		}
		out := []string{}
		for _, item := range found {
			out = append(out, item.Name)
		}
		return out
	}
	for _, tc := range []struct {
		query       string
		page, limit int
		want        []string
	}{
		{"", 1, 3, []string{"Photography", "futsal night", "100% Futsal"}},
		{"", 2, 3, []string{"Chess"}},
		{"FUTSAL", 1, 20, []string{"futsal night", "100% Futsal"}},
		{"0%", 1, 20, []string{"100% Futsal"}},
	} {
		if got := names(tc.query, tc.page, tc.limit); !reflect.DeepEqual(got, tc.want) {
			t.Errorf("%q page %d: got %v, want %v", tc.query, tc.page, got, tc.want)
		}
	}
	found, _ := repo.FindDiscover("night", nil, 1, 20)
	faces := []uint{}
	for _, m := range found[0].TopMembers {
		faces = append(faces, m.UserID)
	}
	if want := []uint{7, 6, 5, 4, 3}; !reflect.DeepEqual(faces, want) {
		t.Errorf("faces: got %v, want the five most followed %v", faces, want)
	}
}
