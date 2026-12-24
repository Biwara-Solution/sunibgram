package explorerepo_test

import (
	"context"
	"fmt"
	"reflect"
	"testing"

	"github.com/google/uuid"

	exploremodel "github.com/sunibgram/domain/model/explore"
	explorerepo "github.com/sunibgram/infrastructure/repository/explore"
	"github.com/sunibgram/infrastructure/testdb"
)

func TestSearch(t *testing.T) {
	db, c := testdb.Open(t)
	exec := func(sql string, args ...any) {
		t.Helper()
		if err := db.Exec(sql, args...).Error; err != nil {
			t.Fatal(err)
		}
	}
	for i, username := range []string{"viewer", "rina", "rina_w", "karina", "budi", "rinaldi", "rina_blocked"} {
		id := i + 1
		exec("INSERT INTO users (user_id, name, user_name, email, password, role_id, created_at) VALUES (?, ?, ?, ?, 'x', 1, now())", id, fmt.Sprintf("Person %d", id), username, username+"@binus.ac.id")
	}
	exec("INSERT INTO user_profiles (user_id, bio) VALUES (5, 'Friend of Rina')")
	exec("INSERT INTO user_stats (user_id, follower_count) VALUES (3, 5), (6, 90), (4, 2), (5, 500)")
	// The viewer follows karina and budi. Budi follows rinaldi. Rina follows the viewer.
	exec("INSERT INTO user_relationships (follower_id, following_id, created_at) VALUES (1, 4, now()), (1, 5, now()), (5, 6, now()), (2, 1, now())")
	exec("INSERT INTO user_blocks (blocker_id, blocked_id, created_at) VALUES (7, 1, now())")
	exec(`INSERT INTO communities (community_id, user_id, name, description, visibility, member_count) VALUES
		(1, 2, 'Campus chess', '', 'PUBLIC', 50), (2, 2, 'Chess club', '', 'PRIVATE', 3), (3, 2, '100% chess', '', 'PUBLIC', 9)`)
	exec("INSERT INTO community_requests (community_id, user_id, status) VALUES (2, 1, 'PENDING')")
	ctx := context.Background()
	repo := explorerepo.NewExploreRepository(db, c)

	names := func(query string, page, limit int) []string {
		t.Helper()
		people, err := repo.FindPeople(ctx, query, 1, page, limit)
		if err != nil {
			t.Fatal(err)
		}
		out := []string{}
		for _, p := range people {
			out = append(out, p.Username)
			switch p.Username {
			case "rina":
				if !p.FollowsYou || p.IsFollowing {
					t.Errorf("rina follows the viewer, not the other way: %+v", p)
				}
			case "rinaldi":
				if p.MutualCount != 1 {
					t.Errorf("one followed person follows rinaldi, got %d", p.MutualCount)
				}
			}
		}
		return out
	}
	// The exact name, followed people, names that start with it, then the rest. The one who blocked the viewer is gone.
	want := []string{"rina", "budi", "karina", "rinaldi", "rina_w"}
	if got := names("RINA", 1, 20); !reflect.DeepEqual(got, want) {
		t.Errorf("people: got %v, want %v", got, want)
	}
	if got := append(names("rina", 1, 3), names("rina", 2, 3)...); !reflect.DeepEqual(got, want) {
		t.Errorf("two pages: got %v, want %v", got, want)
	}
	if got := names("rina_", 1, 20); !reflect.DeepEqual(got, []string{"rina_w"}) {
		t.Errorf("_ must match only itself, got %v", got)
	}

	communities, err := repo.FindCommunities(ctx, exploremodel.CommunityFilter{Query: "chess"}, 1, 1, 20)
	if err != nil {
		t.Fatal(err)
	}
	if len(communities) != 3 || communities[0].Name != "Chess club" || communities[1].Name != "Campus chess" {
		t.Fatalf("communities: want the name that starts with the word, then the largest, got %+v", communities)
	}
	if !communities[0].IsPrivate || !communities[0].IsRequested || communities[1].IsPrivate || communities[1].IsRequested {
		t.Errorf("private and requested are wrong: %+v", communities)
	}

	exec("INSERT INTO categories (id, name) VALUES ('00000000-0000-0000-0000-000000000001', 'Games')")
	exec("UPDATE communities SET category_id = '00000000-0000-0000-0000-000000000001' WHERE community_id = 3")
	exec("INSERT INTO communities (community_id, user_id, name, member_count) VALUES (4, 2, 'Film', 2)")
	exec("INSERT INTO community_members (community_id, user_id, joined_at) VALUES (1, 1, now() - interval '2 days'), (3, 1, now()), (4, 1, now() - interval '3 days')")
	exec("INSERT INTO user_community_pins (user_id, community_id, created_at) VALUES (1, 4, now())")
	games := uuid.MustParse("00000000-0000-0000-0000-000000000001")
	for _, list := range []struct {
		name   string
		filter exploremodel.CommunityFilter
		want   []uint
	}{
		{"all, largest first", exploremodel.CommunityFilter{}, []uint{1, 3, 2, 4}},
		{"joined: pinned, then the last joined", exploremodel.CommunityFilter{Membership: exploremodel.CommunitiesJoined}, []uint{4, 3, 1}},
		{"not joined", exploremodel.CommunityFilter{Membership: exploremodel.CommunitiesNotJoined}, []uint{2}},
		{"one category", exploremodel.CommunityFilter{CategoryID: &games}, []uint{3}},
	} {
		found, err := repo.FindCommunities(ctx, list.filter, 1, 1, 20)
		if err != nil {
			t.Fatal(err)
		}
		got := []uint{}
		for _, community := range found {
			got = append(got, community.CommunityID)
		}
		if !reflect.DeepEqual(got, list.want) {
			t.Errorf("%s: got %v, want %v", list.name, got, list.want)
		}
	}
}
