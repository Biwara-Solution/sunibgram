package threadrepo_test

import (
	"context"
	"fmt"
	"reflect"
	"slices"
	"testing"
	"time"

	"gorm.io/gorm"

	threaduc "github.com/sunibgram/application/usecase/thread"
	bookmarkmodel "github.com/sunibgram/domain/model/bookmark"
	likemodel "github.com/sunibgram/domain/model/like"
	threadmodel "github.com/sunibgram/domain/model/thread"
	bookmarkrepo "github.com/sunibgram/infrastructure/repository/bookmark"
	likerepo "github.com/sunibgram/infrastructure/repository/like"
	threadrepo "github.com/sunibgram/infrastructure/repository/thread"
	"github.com/sunibgram/infrastructure/testdb"
)

var ctx = context.Background()

func must(t *testing.T, err error) {
	t.Helper()
	if err != nil {
		t.Fatal(err)
	}
}

func addUsers(t *testing.T, db *gorm.DB, ids ...uint) {
	t.Helper()
	for _, id := range ids {
		must(t, db.Exec("INSERT INTO users (user_id, name, user_name, email, password, role_id) VALUES (?, ?, ?, ?, 'x', 1)",
			id, fmt.Sprintf("User %d", id), fmt.Sprintf("user%d", id), fmt.Sprintf("user%d@binus.ac.id", id)).Error)
		must(t, db.Exec("INSERT INTO user_settings (user_id, is_private) VALUES (?, false)", id).Error)
	}
}

func post(t *testing.T, db *gorm.DB, author uint, at time.Time, change func(*threadmodel.Thread)) uint {
	t.Helper()
	p := threadmodel.Thread{UserID: author, Type: threadmodel.ThreadTypePost, Content: "post", CreatedAt: at}
	if change != nil {
		change(&p)
	}
	must(t, db.Create(&p).Error)
	return p.ThreadID
}

func ids(page *threadmodel.Page) []uint {
	out := []uint{}
	for _, p := range page.Threads {
		out = append(out, p.ThreadID)
	}
	return out
}

func TestPagesNeitherRepeatNorSkipPosts(t *testing.T) {
	db, c := testdb.Open(t)
	repo := threadrepo.NewThreadRepository(db, db, c)
	addUsers(t, db, 1, 2)
	start := time.Now().Add(-time.Hour)
	want := []uint{}
	for i := 0; i < 25; i++ {
		// Groups of five share one time, so the id has to decide.
		id := post(t, db, 1, start.Add(time.Duration(i/5)*time.Minute), nil)
		want = append([]uint{id}, want...)
	}
	got, cursor := []uint{}, ""
	for {
		page, err := repo.List(ctx, 2, threadmodel.ListFilter{AuthorID: 1}, cursor, 4)
		must(t, err)
		got = append(got, ids(page)...)
		post(t, db, 1, time.Now(), nil) // someone posts while the student scrolls
		if cursor = page.NextCursor; cursor == "" {
			break
		}
	}
	if !reflect.DeepEqual(got, want) {
		t.Errorf("got %v\nwant %v", got, want)
	}
	for _, bad := range []string{"x", "1", "1_x", "_"} {
		if _, err := repo.List(ctx, 2, threadmodel.ListFilter{}, bad, 4); err == nil || err.Error() != "invalid cursor" {
			t.Errorf("cursor %q: got %v", bad, err)
		}
	}
}

func TestLikedAndSavedListsFollowTheTimeOfTheAction(t *testing.T) {
	db, c := testdb.Open(t)
	repo := threadrepo.NewThreadRepository(db, db, c)
	addUsers(t, db, 1, 2)
	now := time.Now()
	older, newer := post(t, db, 1, now.Add(-2*time.Hour), nil), post(t, db, 1, now.Add(-time.Hour), nil)
	for _, table := range []string{"likes", "bookmarks"} {
		must(t, db.Exec("INSERT INTO "+table+" (user_id, thread_id, created_at) VALUES (2, ?, ?), (2, ?, ?)",
			newer, now.Add(-2*time.Minute), older, now.Add(-time.Minute)).Error)
	}
	for name, filter := range map[string]threadmodel.ListFilter{"liked": {LikedByViewer: true}, "saved": {SavedByViewer: true}} {
		first, err := repo.List(ctx, 2, filter, "", 1)
		must(t, err)
		second, err := repo.List(ctx, 2, filter, first.NextCursor, 1)
		must(t, err)
		if got := append(ids(first), ids(second)...); !reflect.DeepEqual(got, []uint{older, newer}) || second.NextCursor != "" {
			t.Errorf("%s: got %v, next %q", name, got, second.NextCursor)
		}
		if len(first.ActionAt) != 1 || first.ActionAt[0].Sub(now) > -59*time.Second {
			t.Errorf("%s: wrong time of the action: %v", name, first.ActionAt)
		}
	}
}

func TestReplyIsHiddenWithThePostItAnswers(t *testing.T) {
	db, c := testdb.Open(t)
	repo := threadrepo.NewThreadRepository(db, db, c)
	addUsers(t, db, 1, 2, 3)
	question := post(t, db, 1, time.Now(), nil)
	answer := post(t, db, 2, time.Now(), func(p *threadmodel.Thread) {
		p.Type, p.ParentID, p.RootID = threadmodel.ThreadTypeReply, &question, &question
	})
	replies := threadmodel.ListFilter{AuthorID: 2}
	page, err := repo.List(ctx, 3, replies, "", 10)
	must(t, err)
	if !reflect.DeepEqual(ids(page), []uint{answer}) || page.Parents[0] == nil || page.Parents[0].ThreadID != question {
		t.Fatalf("a visible reply must come with the post it answers, got %v", ids(page))
	}
	must(t, db.Exec("UPDATE user_settings SET is_private = true WHERE user_id = 1").Error)
	page, err = repo.List(ctx, 3, replies, "", 10)
	must(t, err)
	if len(page.Threads) != 0 {
		t.Error("a reply to a private account must be hidden from a stranger")
	}
	// Opened by its address the reply shows, but not the post it answers.
	page, err = repo.FindAround(ctx, 3, answer)
	must(t, err)
	if !reflect.DeepEqual(ids(page), []uint{answer}) || page.Parents[0] != nil {
		t.Errorf("a stranger who opens the reply got %v and the post %+v", ids(page), page.Parents)
	}
	must(t, db.Exec("DELETE FROM threads WHERE thread_id = ?", question).Error)
	for viewer, want := range map[uint]int{2: 1, 3: 0} {
		page, err = repo.List(ctx, viewer, replies, "", 10)
		must(t, err)
		if len(page.Threads) != want {
			t.Errorf("after the post is deleted, person %d must find %d replies, got %d", viewer, want, len(page.Threads))
		}
	}
}

func TestListsShowChangesAtOnce(t *testing.T) {
	db, c := testdb.Open(t)
	repo := threadrepo.NewThreadRepository(db, db, c)
	likes, bookmarks := likerepo.NewLikeRepository(db, db, c), bookmarkrepo.NewBookmarkRepository(db, db, c)
	addUsers(t, db, 1, 2)
	id := post(t, db, 1, time.Now(), nil)
	repost := post(t, db, 2, time.Now(), func(p *threadmodel.Thread) {
		p.Type, p.Content, p.OriginalThreadID = threadmodel.ThreadTypeRepost, "", &id
	})
	// The original, as shown in the list of its author and inside the repost.
	seen := func() []threadmodel.Thread {
		t.Helper()
		out := []threadmodel.Thread{}
		for _, author := range []uint{1, 2} {
			page, err := repo.List(ctx, 2, threadmodel.ListFilter{AuthorID: author}, "", 10)
			must(t, err)
			for _, p := range page.Threads {
				if p.ThreadID == repost {
					out = append(out, *p.OriginalThread)
				} else {
					out = append(out, p)
				}
			}
		}
		return out
	}
	check := func(step string, ok func(threadmodel.Thread) bool) {
		t.Helper()
		posts := seen()
		if len(posts) != 2 {
			t.Fatalf("%s: got %d posts, want 2", step, len(posts))
		}
		for _, p := range posts {
			if !ok(p) {
				t.Errorf("%s: the list still shows the old post: %+v", step, p)
			}
		}
	}
	check("start", func(p threadmodel.Thread) bool { return p.LikeCount == 0 })

	must(t, likes.Save(&likemodel.Like{UserID: 2, ThreadID: id}))
	must(t, bookmarks.Save(&bookmarkmodel.Bookmark{UserID: 2, ThreadID: id}))
	check("like and save", func(p threadmodel.Thread) bool { return p.LikeCount == 1 && p.BookmarkCount == 1 })
	flags, err := repo.ViewerFlags(ctx, 2, []uint{id})
	must(t, err)
	if want := (threadmodel.ViewerFlags{Liked: true, Saved: true, Reposted: true}); flags[id] != want {
		t.Errorf("flags: got %+v, want %+v", flags[id], want)
	}

	follow := func(from, to uint) {
		must(t, db.Exec("INSERT INTO user_relationships (follower_id, following_id) VALUES (?, ?)", from, to).Error)
	}
	replies := func(step string, permission threadmodel.ReplyPermission, following, cannotReply bool) {
		t.Helper()
		must(t, repo.UpdateReplyPermission(id, permission))
		flags, err := repo.ViewerFlags(ctx, 2, []uint{id})
		must(t, err)
		if f := flags[id]; f.Following != following || f.CannotReply != cannotReply {
			t.Errorf("%s: got %+v, want following %v and cannot reply %v", step, f, following, cannotReply)
		}
	}
	replies("a stranger", threadmodel.ReplyPermissionFollowing, false, true)
	follow(2, 1)
	replies("following the author is not enough", threadmodel.ReplyPermissionFollowing, true, true)
	must(t, db.Exec("DELETE FROM user_relationships").Error)
	follow(1, 2)
	replies("the author follows the viewer", threadmodel.ReplyPermissionFollowing, false, false)
	replies("that is not mutual", threadmodel.ReplyPermissionMutual, false, true)
	follow(2, 1)
	replies("both follow", threadmodel.ReplyPermissionMutual, true, false)
	replies("everyone", threadmodel.ReplyPermissionEveryone, true, false)

	must(t, likes.Delete(2, id))
	check("unlike", func(p threadmodel.Thread) bool { return p.LikeCount == 0 })

	stored, err := repo.FindByID(id)
	must(t, err)
	stored.Content = "edited"
	must(t, repo.Update(stored))
	check("edit", func(p threadmodel.Thread) bool { return p.Content == "edited" })

	must(t, repo.Delete(id))
	if left := seen(); len(left) != 0 {
		t.Errorf("a deleted post must leave every list, got %+v", left)
	}
}

func TestForYouKeepsItsOrderThenShowsOlderPosts(t *testing.T) {
	db, c := testdb.Open(t)
	repo := threadrepo.NewThreadRepository(db, db, c)
	addUsers(t, db, 1, 2, 3, 4, 9)
	now := time.Now()
	recent, old := map[uint]bool{}, []uint{}
	for i := 0; i < 12; i++ {
		recent[post(t, db, uint(1+i%4), now.Add(-time.Duration(i+1)*time.Hour), nil)] = true
	}
	for i := 0; i < 6; i++ {
		old = append(old, post(t, db, 1, now.Add(-time.Duration(30+i)*24*time.Hour), nil))
	}
	first, err := repo.ForYou(ctx, 9, "", 5)
	must(t, err)
	got := ids(first)
	for cursor := first.NextCursor; cursor != ""; {
		// Reactions change the score of every post, but not the order of this visit.
		must(t, db.Exec("UPDATE threads SET feed_score = random() * 100").Error)
		page, err := repo.ForYou(ctx, 9, cursor, 5)
		must(t, err)
		got = append(got, ids(page)...)
		cursor = page.NextCursor
	}
	again, err := repo.ForYou(ctx, 9, first.NextCursor, 5)
	must(t, err)
	if !reflect.DeepEqual(ids(again), got[5:10]) {
		t.Errorf("the same page changed: %v, was %v", ids(again), got[5:10])
	}
	if len(got) != 18 || !reflect.DeepEqual(got[12:], old) {
		t.Fatalf("want 12 ranked posts, then %v, got %v", old, got)
	}
	for _, id := range got[:12] {
		if !recent[id] {
			t.Errorf("post %d is repeated or not recent", id)
		}
		delete(recent, id)
	}
	if _, err := repo.ForYou(ctx, 9, "r.x.1", 5); err == nil || err.Error() != "invalid cursor" {
		t.Errorf("got %v", err)
	}
}

// The newest and popular posts are read once for everybody. What one person may not see or does
// not want must still be left out for them alone.
func TestForYouSharedPostsKeepPrivacy(t *testing.T) {
	db, c := testdb.Open(t)
	repo := threadrepo.NewThreadRepository(db, db, c)
	addUsers(t, db, 1, 2, 3, 8, 9)
	now := time.Now()
	for i := 0; i < 25; i++ { // enough posts for the shared lists to be cached
		post(t, db, 1, now.Add(-time.Duration(i+10)*time.Minute), nil)
	}
	private := post(t, db, 2, now.Add(-time.Minute), nil)
	blocked := post(t, db, 3, now.Add(-2*time.Minute), nil)
	hidden := post(t, db, 1, now.Add(-3*time.Minute), nil)
	must(t, db.Exec("INSERT INTO user_settings (user_id, is_private) VALUES (2, true) ON CONFLICT (user_id) DO UPDATE SET is_private = true").Error)
	must(t, db.Exec("INSERT INTO user_relationships (follower_id, following_id) VALUES (8, 2)").Error)
	must(t, db.Exec("INSERT INTO user_blocks (blocker_id, blocked_id) VALUES (3, 9)").Error)
	must(t, db.Exec("INSERT INTO post_hidden (user_id, thread_id) VALUES (9, ?)", hidden).Error)

	sees := func(viewer uint) map[uint]bool {
		t.Helper()
		page, err := repo.ForYou(ctx, viewer, "", 50)
		must(t, err)
		out := map[uint]bool{}
		for _, id := range ids(page) {
			out[id] = true
		}
		return out
	}
	first, second := sees(8), sees(9)
	for _, id := range []uint{private, blocked, hidden} {
		if !first[id] {
			t.Errorf("person 8 may see post %d, but it is missing", id)
		}
		if second[id] {
			t.Errorf("person 9 must not see post %d", id)
		}
	}
	if len(second) != 25 {
		t.Errorf("person 9 sees %d posts, want 25", len(second))
	}
}

func TestNewCountLeavesOutWhatTheViewerCannotSee(t *testing.T) {
	db, c := testdb.Open(t)
	repo := threadrepo.NewThreadRepository(db, db, c)
	addUsers(t, db, 1, 2, 3)
	must(t, db.Exec("UPDATE user_settings SET is_private = true WHERE user_id = 3").Error)
	post(t, db, 1, time.Now(), nil)
	since, err := repo.LastID(ctx)
	must(t, err)
	post(t, db, 1, time.Now(), nil)
	post(t, db, 2, time.Now(), nil) // the viewer's own
	post(t, db, 3, time.Now(), nil) // private account
	count, err := repo.CountNew(ctx, 2, since)
	must(t, err)
	if count != 1 {
		t.Errorf("got %d new posts, want 1", count)
	}
}

func TestTopListRanksByReactions(t *testing.T) {
	db, c := testdb.Open(t)
	repo := threadrepo.NewThreadRepository(db, db, c)
	addUsers(t, db, 1)
	quiet := post(t, db, 1, time.Now(), nil)
	liked := post(t, db, 1, time.Now(), func(p *threadmodel.Thread) { p.LikeCount = 5 })
	discussed := post(t, db, 1, time.Now(), func(p *threadmodel.Thread) { p.CommentCount = 3 })
	for sort, want := range map[threadmodel.ListSort][]uint{
		threadmodel.ListTop:   {discussed, liked, quiet},
		threadmodel.ListLikes: {liked, discussed, quiet},
	} {
		first, err := repo.List(ctx, 1, threadmodel.ListFilter{Sort: sort}, "", 2)
		must(t, err)
		second, err := repo.List(ctx, 1, threadmodel.ListFilter{Sort: sort}, first.NextCursor, 2)
		must(t, err)
		if got := append(ids(first), ids(second)...); !reflect.DeepEqual(got, want) || second.NextCursor != "" {
			t.Errorf("%s: got %v, want %v", sort, got, want)
		}
	}
	fresh := post(t, db, 1, time.Now(), nil)
	page, err := repo.List(ctx, 1, threadmodel.ListFilter{Sort: threadmodel.ListTop}, "", 10)
	must(t, err)
	if !slices.Contains(ids(page), fresh) {
		t.Error("a new post is missing from a short Top list")
	}
}

// Following and My communities are read in two ways, depending on how many there are. Both must
// give the same posts in the same order.
func TestFollowingIsTheSameForFewAndMany(t *testing.T) {
	db, c := testdb.Open(t)
	repo := threadrepo.NewThreadRepository(db, db, c)
	addUsers(t, db, 1, 2, 3, 4, 5)
	must(t, db.Exec("INSERT INTO user_relationships (follower_id, following_id) VALUES (1,2),(1,3),(1,4)").Error)
	must(t, db.Exec("INSERT INTO user_blocks (blocker_id, blocked_id) VALUES (4,1)").Error)
	must(t, db.Exec("INSERT INTO communities (community_id, user_id, name) VALUES (1,2,'a'),(2,2,'b')").Error)
	must(t, db.Exec("INSERT INTO community_members (community_id, user_id) VALUES (1,1)").Error)
	start := time.Now().Add(-time.Hour)
	community := uint(1)
	var following, mine []uint
	for i := range 20 {
		author := uint(2 + i%4) // 4 blocked the viewer, 5 is not followed
		id := post(t, db, author, start.Add(time.Duration(i)*time.Second), func(p *threadmodel.Thread) {
			if i%3 == 0 {
				p.CommunityID = &community
			}
		})
		if author == 2 || author == 3 {
			following = append([]uint{id}, following...)
		}
		if i%3 == 0 && author != 4 {
			mine = append([]uint{id}, mine...)
		}
	}
	read := func(f threadmodel.ListFilter) (ids []uint) {
		for cursor := ""; ; {
			page, err := repo.List(ctx, 1, f, cursor, 3)
			must(t, err)
			for _, p := range page.Threads {
				ids = append(ids, p.ThreadID)
			}
			if cursor = page.NextCursor; cursor == "" {
				return ids
			}
		}
	}
	check := func(when string) {
		t.Helper()
		if got := read(threadmodel.ListFilter{Following: true}); !slices.Equal(got, following) {
			t.Errorf("%s, following: %v, want %v", when, got, following)
		}
		if got := read(threadmodel.ListFilter{MyCommunities: true}); !slices.Equal(got, mine) {
			t.Errorf("%s, my communities: %v, want %v", when, got, mine)
		}
	}
	check("few")
	// More than a page looks at first, and the viewer may see none of them.
	for i := range 20 {
		post(t, db, 4, start.Add(time.Hour+time.Duration(i)*time.Second), func(p *threadmodel.Thread) { p.CommunityID = &community })
	}
	check("few, with hidden newest posts")
	must(t, db.Exec(`INSERT INTO users (user_id, name, user_name, email, password, role_id)
		SELECT i, 'x', 'x'||i, 'x'||i||'@test', 'x', 1 FROM generate_series(1000, 1600) i`).Error)
	must(t, db.Exec("INSERT INTO user_relationships (follower_id, following_id) SELECT 1, i FROM generate_series(1000, 1600) i").Error)
	must(t, db.Exec("INSERT INTO communities (community_id, user_id, name) SELECT i, 2, 'c'||i FROM generate_series(1000, 1600) i").Error)
	must(t, db.Exec("INSERT INTO community_members (community_id, user_id) SELECT i, 1 FROM generate_series(1000, 1600) i").Error)
	check("many")
}

func TestSearchFilters(t *testing.T) {
	db, c := testdb.Open(t)
	repo := threadrepo.NewThreadRepository(db, db, c)
	addUsers(t, db, 1, 2, 3)
	word := func(p *threadmodel.Thread) { p.Content = "my thesis" }
	old := post(t, db, 1, time.Now().Add(-72*time.Hour), word)
	mine := post(t, db, 1, time.Now().Add(-2*time.Hour), word)
	theirs := post(t, db, 2, time.Now().Add(-time.Hour), word)
	post(t, db, 2, time.Now(), nil)
	for name, test := range map[string]struct {
		filter threadmodel.ListFilter
		want   []uint
	}{
		"word":     {threadmodel.ListFilter{}, []uint{theirs, mine, old}},
		"days":     {threadmodel.ListFilter{Days: 1}, []uint{theirs, mine}},
		"author":   {threadmodel.ListFilter{Author: "USER1"}, []uint{mine, old}},
		"wildcard": {threadmodel.ListFilter{Author: "user_"}, []uint{}},
		"both":     {threadmodel.ListFilter{Author: "user1", Days: 1}, []uint{mine}},
	} {
		test.filter.Query = "thesis"
		page, err := repo.List(ctx, 3, test.filter, "", 10)
		must(t, err)
		if got := ids(page); !slices.Equal(got, test.want) {
			t.Errorf("%s: got %v, want %v", name, got, test.want)
		}
	}
}

func TestLeaveCommunity(t *testing.T) {
	db, c := testdb.Open(t)
	repo := threadrepo.NewThreadRepository(db, db, c)
	addUsers(t, db, 1, 2)
	must(t, db.Exec("INSERT INTO communities (community_id, user_id, name) VALUES (1, 1, 'c')").Error)
	in := uint(1)
	now := time.Now()
	root := post(t, db, 1, now, func(p *threadmodel.Thread) { p.CommunityID = &in })
	reply := post(t, db, 2, now, func(p *threadmodel.Thread) { p.CommunityID, p.ParentID, p.RootID = &in, &root, &root })
	repost := post(t, db, 2, now, func(p *threadmodel.Thread) {
		p.CommunityID, p.OriginalThreadID, p.Type = &in, &reply, threadmodel.ThreadTypeRepost
	})
	other := post(t, db, 1, now, func(p *threadmodel.Thread) { p.CommunityID = &in })
	quote := post(t, db, 2, now, func(p *threadmodel.Thread) { p.CommunityID, p.OriginalThreadID = &in, &root })
	must(t, db.Exec("INSERT INTO community_thread_pins (community_id, thread_id, created_at) VALUES (1, ?, now())", root).Error)
	if _, err := repo.FindByID(root); err != nil { // now it is in the cache
		t.Fatal(err)
	}

	must(t, repo.LeaveCommunity(root))
	for _, id := range []uint{root, reply, repost, other, quote} {
		p, err := repo.FindByID(id)
		must(t, err)
		if stays := id == other || id == quote; (p.CommunityID != nil) != stays {
			t.Errorf("post %d: community %v, should stay: %v", id, p.CommunityID, stays)
		}
	}
	var pins int64
	must(t, db.Table("community_thread_pins").Count(&pins).Error)
	if pins != 0 {
		t.Error("the post is still pinned in the community")
	}
}

func TestQuotesShowOnlyWhatTheViewerMaySee(t *testing.T) {
	db, c := testdb.Open(t)
	repo := threadrepo.NewThreadRepository(db, db, c)
	posts := threaduc.NewThreadService(repo, nil, nil, nil, nil, nil, nil, nil, nil, nil)
	addUsers(t, db, 1, 2, 3)
	must(t, db.Exec("UPDATE user_settings SET is_private = true WHERE user_id = 1").Error)
	must(t, db.Exec("INSERT INTO user_relationships (follower_id, following_id) VALUES (2, 1)").Error)
	now := time.Now()
	secret, open, gone := post(t, db, 1, now, nil), post(t, db, 2, now, nil), post(t, db, 2, now, nil)
	quote := post(t, db, 3, now, func(p *threadmodel.Thread) { p.OriginalThreadID = &gone })
	must(t, repo.Delete(gone))

	for viewer, sees := range map[uint]bool{1: true, 2: true, 3: false} {
		quoted, err := posts.Quoted(viewer, []uint{secret, open, gone})
		must(t, err)
		if (quoted[secret] != nil) != sees {
			t.Errorf("viewer %d: sees the private post: %v, want %v", viewer, quoted[secret] != nil, sees)
		}
		if quoted[open] == nil {
			t.Errorf("viewer %d does not see the open post", viewer)
		}
		if _, exists := quoted[gone]; exists {
			t.Error("a deleted post must be missing")
		}
		if _, exists := quoted[secret]; !exists {
			t.Error("a post that is not visible is not a deleted post")
		}
	}
	if ok, err := repo.CanSee(3, quote); err != nil || !ok {
		t.Error("the quote must stay when its post is deleted", err)
	}
}

func TestReactionsAndQuotes(t *testing.T) {
	db, c := testdb.Open(t)
	repo := threadrepo.NewThreadRepository(db, db, c)
	addUsers(t, db, 1, 2, 3, 4, 5)
	now := time.Now()
	p := post(t, db, 1, now, nil)
	// 2 likes and reposts, 3 likes from a private account that 4 follows, 5 is blocked by 4.
	for user, minutes := range map[int]int{2: 1, 3: 2, 5: 3} {
		must(t, db.Exec("INSERT INTO likes (user_id, thread_id, created_at) VALUES (?, ?, now() + make_interval(mins => ?))", user, p, minutes).Error)
	}
	post(t, db, 2, now.Add(4*time.Minute), func(r *threadmodel.Thread) { r.OriginalThreadID, r.Type = &p, threadmodel.ThreadTypeRepost })
	quote := func(user uint) uint {
		return post(t, db, user, now, func(q *threadmodel.Thread) { q.OriginalThreadID = &p })
	}
	open := quote(2)
	quote(3)
	must(t, db.Exec("UPDATE user_settings SET is_private = true WHERE user_id = 3").Error)
	must(t, db.Exec("INSERT INTO user_relationships (follower_id, following_id) VALUES (4, 3)").Error)
	must(t, db.Exec("INSERT INTO user_blocks (blocker_id, blocked_id) VALUES (4, 5)").Error)

	for _, tc := range []struct {
		viewer uint
		kind   string
		want   []uint
	}{
		{1, "", []uint{2, 5, 3}}, // the author sees the private account
		{2, "", []uint{2, 5}},
		{4, "", []uint{2, 3}},
		{4, "reposts", []uint{2}},
		{2, "likes", []uint{5, 2}},
	} {
		got, _, err := repo.Reactions(t.Context(), tc.viewer, p, tc.kind, "", 20)
		must(t, err)
		// One by one, everybody comes once and in the same order.
		cursor := ""
		for i := range got {
			one, next, err := repo.Reactions(t.Context(), tc.viewer, p, tc.kind, cursor, 1)
			must(t, err)
			if len(one) != 1 || one[0].UserID != got[i].UserID {
				t.Fatalf("viewer %d, %q: place %d is %+v, want person %d", tc.viewer, tc.kind, i, one, got[i].UserID)
			}
			cursor = next
		}
		ids := make([]uint, len(got))
		for i, r := range got {
			ids[i] = r.UserID
			if r.UserID == 2 && (r.Liked != (tc.kind != "reposts") || r.Reposted != (tc.kind != "likes")) {
				t.Errorf("viewer %d, %q: person 2 is %+v", tc.viewer, tc.kind, r)
			}
		}
		if !slices.Equal(ids, tc.want) {
			t.Errorf("viewer %d, %q: got %v, want %v", tc.viewer, tc.kind, ids, tc.want)
		}
	}

	count, err := repo.CountQuotes(t.Context(), 2, p)
	must(t, err)
	page, err := repo.List(t.Context(), 2, threadmodel.ListFilter{QuoteOf: p}, "", 20)
	must(t, err)
	if count != 1 || len(page.Threads) != 1 || page.Threads[0].ThreadID != open {
		t.Errorf("a stranger sees %d quotes and %d rows, want only the open one", count, len(page.Threads))
	}
}

// A student who follows nobody and did nothing yet still gets a feed: what others like first, only
// the last seven days, and older posts after it.
func TestForYouOfANewStudent(t *testing.T) {
	db, c := testdb.Open(t)
	repo := threadrepo.NewThreadRepository(db, db, c)
	addUsers(t, db, 1, 2, 3, 4, 9)
	now := time.Now()
	liked := func(p *threadmodel.Thread) { p.LikeCount, p.CommentCount, p.FeedScore = 40, 20, 100 }
	tooOld := post(t, db, 1, now.Add(-7*24*time.Hour-time.Minute), liked)
	lastDay := post(t, db, 2, now.Add(-7*24*time.Hour+time.Hour), nil)
	plain := post(t, db, 3, now.Add(-2*time.Hour), nil)
	popular := post(t, db, 4, now.Add(-2*time.Hour), liked)
	must(t, db.Exec("UPDATE threads SET view_count = 100").Error)
	page, err := repo.ForYou(ctx, 9, "", 10)
	must(t, err)
	if want := []uint{popular, plain, lastDay, tooOld}; !reflect.DeepEqual(ids(page), want) {
		t.Errorf("got %v, want %v", ids(page), want)
	}
	if len(page.Reasons) != 3 || page.Reasons[0].Kind != threadmodel.ReasonPopular || page.Reasons[1].Kind != threadmodel.ReasonNew {
		t.Errorf("reasons %v, want popular, new, new and none for the old post", page.Reasons)
	}
}
