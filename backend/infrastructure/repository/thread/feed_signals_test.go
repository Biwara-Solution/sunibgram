package threadrepo_test

import (
	"slices"
	"sync"
	"testing"
	"time"

	threadmodel "github.com/sunibgram/domain/model/thread"
	threadrepo "github.com/sunibgram/infrastructure/repository/thread"
	"github.com/sunibgram/infrastructure/testdb"
)

func TestForYouReasonsAndRecords(t *testing.T) {
	db, c := testdb.Open(t)
	repo := threadrepo.NewThreadRepository(db, db, c)
	addUsers(t, db, 1, 2, 3, 4, 5, 6, 9)
	now := time.Now()
	const me = 9
	must(t, db.Exec("INSERT INTO communities (community_id, user_id, name, visibility) VALUES (7, 1, 'Design', 'PUBLIC')").Error)
	must(t, db.Exec("INSERT INTO community_members (community_id, user_id, role) VALUES (7, ?, 'MEMBER')", me).Error)
	must(t, db.Exec("INSERT INTO user_relationships (follower_id, following_id) VALUES (?, 1), (?, 2)", me, me).Error)

	hour := func(n int) time.Time { return now.Add(-time.Duration(n) * time.Hour) }
	inDesign := func(p *threadmodel.Thread) { id := uint(7); p.CommunityID = &id }
	followed := post(t, db, 2, hour(2), nil)
	liked := post(t, db, 3, hour(2), nil)
	community := post(t, db, 4, hour(2), inDesign)
	stranger := post(t, db, 5, hour(2), nil)
	friend := post(t, db, 1, hour(2), nil)
	mine := post(t, db, me, now.Add(-time.Minute), nil)
	must(t, db.Exec("INSERT INTO likes (user_id, thread_id, created_at) VALUES (1, ?, now()), (2, ?, now())", liked, liked).Error)
	// I answered user 1 three times, on posts too old for the feed.
	for i := 0; i < 3; i++ {
		old := post(t, db, 1, now.Add(-20*24*time.Hour), nil)
		post(t, db, me, now.Add(-20*24*time.Hour), func(p *threadmodel.Thread) { p.ParentID = &old })
	}

	feed := func() map[uint]threadmodel.FeedReason {
		t.Helper()
		page, err := repo.ForYou(ctx, me, "", 20)
		must(t, err)
		out := map[uint]threadmodel.FeedReason{}
		for i, p := range page.Threads {
			var reason threadmodel.FeedReason
			if i < len(page.Reasons) {
				reason = page.Reasons[i]
			}
			out[p.ThreadID] = reason
		}
		if page.Threads[0].ThreadID != mine {
			t.Errorf("my new post is not first: %v", ids(page))
		}
		return out
	}
	got := feed()
	for id, want := range map[uint]threadmodel.FeedReason{
		friend:    {Kind: threadmodel.ReasonReplies},
		followed:  {Kind: threadmodel.ReasonFollowing},
		liked:     {Kind: threadmodel.ReasonFriends, Count: 2},
		community: {Kind: threadmodel.ReasonCommunity},
		stranger:  {Kind: threadmodel.ReasonNew},
	} {
		if got[id] != want {
			t.Errorf("post %d: reason %+v, want %+v", id, got[id], want)
		}
	}

	// Seen: people are counted once, the author never, and a repost counts for the post behind it.
	views := func(id uint) (n int) {
		must(t, db.Raw("SELECT view_count FROM threads WHERE thread_id = ?", id).Scan(&n).Error)
		return n
	}
	repost := post(t, db, 2, hour(1), func(p *threadmodel.Thread) { p.Type, p.OriginalThreadID = threadmodel.ThreadTypeRepost, &stranger })
	var wg sync.WaitGroup
	for _, viewer := range []uint{1, 2, 3, 4, 5, 6} {
		wg.Add(1)
		go func() {
			defer wg.Done()
			posts := []threadmodel.SeenPost{{ID: stranger, Seconds: 3}, {ID: followed}, {ID: liked}, {ID: 999999}}
			if viewer%2 == 0 {
				slices.Reverse(posts)
			}
			if err := repo.MarkSeen(ctx, viewer, posts); err != nil {
				t.Errorf("viewer %d: %v", viewer, err)
			}
		}()
	}
	wg.Wait()
	must(t, repo.MarkSeen(ctx, me, []threadmodel.SeenPost{{ID: repost, Seconds: 4}, {ID: stranger, Seconds: 4}}))
	must(t, repo.CountViews(ctx))
	must(t, repo.CountViews(ctx)) // Nothing is counted twice.
	if views(stranger) != 6 || views(followed) != 5 || views(repost) != 0 {
		t.Errorf("views: stranger %d, followed %d, repost %d; want 6, 5, 0", views(stranger), views(followed), views(repost))
	}
	for i := 0; i < 2; i++ {
		if got := feed(); got[repost] == (threadmodel.FeedReason{}) && got[stranger] == (threadmodel.FeedReason{}) {
			t.Fatalf("gone after being seen %d times", i+1)
		}
		must(t, repo.MarkSeen(ctx, me, []threadmodel.SeenPost{{ID: stranger}}))
	}
	page, err := repo.ForYou(ctx, me, "", 20)
	must(t, err)
	if list := ids(page); list[len(list)-1] != stranger || slices.Contains(list, repost) || page.NextCursor != "" {
		t.Errorf("a post seen three times must come after all others and its reposts must go, got %v", list)
	}
	// Someone who has read everything still gets a feed, page by page, each post once.
	var everything []uint
	must(t, db.Raw("SELECT thread_id FROM threads WHERE type = 'POST' ORDER BY created_at DESC, thread_id DESC").Scan(&everything).Error)
	for _, id := range everything {
		for range 3 {
			must(t, repo.MarkSeen(ctx, 6, []threadmodel.SeenPost{{ID: id}}))
		}
	}
	var again []uint
	for cursor := ""; ; {
		page, err := repo.ForYou(ctx, 6, cursor, 2)
		must(t, err)
		again = append(again, ids(page)...)
		if cursor = page.NextCursor; cursor == "" {
			break
		}
	}
	if !slices.Equal(again, everything) {
		t.Errorf("read everything: got %v, want %v", again, everything)
	}

	// Not interested, and undo.
	must(t, repo.Hide(me, community))
	if _, shown := feed()[community]; shown {
		t.Error("a hidden post is still shown")
	}
	must(t, repo.Unhide(me, community))
	if _, shown := feed()[community]; !shown {
		t.Error("undo did not bring the post back")
	}

	// When the feed cannot be ranked it is newest first, never empty.
	must(t, db.Exec("ALTER TABLE likes RENAME TO likes_gone").Error)
	page, err = repo.ForYou(ctx, me, "", 20)
	must(t, db.Exec("ALTER TABLE likes_gone RENAME TO likes").Error)
	must(t, err)
	if list := ids(page); len(list) < 4 || list[0] != mine {
		t.Errorf("want newest first when ranking fails, got %v", list)
	}
}
