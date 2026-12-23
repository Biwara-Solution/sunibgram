package likerepo_test

import (
	"sync"
	"testing"

	communitymembermodel "github.com/sunibgram/domain/model/community_member"
	likemodel "github.com/sunibgram/domain/model/like"
	communitymemberrepo "github.com/sunibgram/infrastructure/repository/community_member"
	followrepo "github.com/sunibgram/infrastructure/repository/follow"
	likerepo "github.com/sunibgram/infrastructure/repository/like"
	"github.com/sunibgram/infrastructure/testdb"
)

// The numbers people see stay right when the same tap arrives many times at once.
func TestCountsNeverDrift(t *testing.T) {
	db, c := testdb.Open(t)
	for _, sql := range []string{
		"INSERT INTO users (user_id, name, user_name, email, password, role_id) SELECT i, 'u'||i, 'u'||i, 'u'||i||'@test', '', (SELECT min(role_id) FROM roles) FROM generate_series(1,2) i",
		"INSERT INTO threads (thread_id, user_id, content) VALUES (1, 1, 'hi')",
		"INSERT INTO communities (community_id, user_id, name) VALUES (1, 1, 'c')",
	} {
		if err := db.Exec(sql).Error; err != nil {
			t.Fatal(err)
		}
	}
	likes := likerepo.NewLikeRepository(db, db, c)
	follows := followrepo.NewFollowRepository(db, db, c)
	members := communitymemberrepo.NewCommunityMemberRepository(db, db, c)
	together := func(do func()) {
		var wg sync.WaitGroup
		for range 10 {
			wg.Add(1)
			go func() { defer wg.Done(); do() }()
		}
		wg.Wait()
	}
	check := func(when string, want int) {
		t.Helper()
		for _, sql := range []string{
			"SELECT like_count FROM threads WHERE thread_id = 1",
			"SELECT member_count - 1 FROM communities WHERE community_id = 1",
			"SELECT coalesce(min(follower_count), 0) FROM user_stats",
			"SELECT coalesce(min(following_count), 0) FROM user_stats",
		} {
			var got int
			if err := db.Raw(sql).Scan(&got).Error; err != nil || got != want {
				t.Errorf("%s: %s = %d, want %d (%v)", when, sql, got, want, err)
			}
		}
	}

	together(func() {
		if err := likes.Save(&likemodel.Like{UserID: 2, ThreadID: 1}); err != nil {
			t.Errorf("like: %v", err)
		}
		_ = members.Save(&communitymembermodel.CommunityMember{CommunityID: 1, UserID: 2, Role: communitymembermodel.CommunityMemberRoleMember})
		_ = follows.Follow(1, 2)
		_ = follows.Follow(2, 1)
	})
	check("after", 1)
	together(func() {
		if err := likes.Delete(2, 1); err != nil {
			t.Errorf("unlike: %v", err)
		}
		_ = members.Delete(1, 2)
		_ = follows.Unfollow(1, 2)
		_ = follows.Unfollow(2, 1)
	})
	check("undone", 0)
}
