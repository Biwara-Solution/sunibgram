package threadrepo_test

import (
	threadsvciface "github.com/sunibgram/domain/service/thread"
	"slices"
	"testing"
	"time"

	threaduc "github.com/sunibgram/application/usecase/thread"
	threadmodel "github.com/sunibgram/domain/model/thread"
	infrarepoShared "github.com/sunibgram/infrastructure/repository/_shared"
	threadrepo "github.com/sunibgram/infrastructure/repository/thread"
	"github.com/sunibgram/infrastructure/testdb"
)

func TestArchivedPostLeavesEveryListAndComesBack(t *testing.T) {
	db, c := testdb.Open(t)
	repo := threadrepo.NewThreadRepository(db, db, c)
	addUsers(t, db, 1, 2, 3)
	must(t, db.Exec("INSERT INTO user_relationships (follower_id, following_id) VALUES (2, 1)").Error)
	now := time.Now().Add(-time.Hour)
	root := post(t, db, 1, now, nil)
	reply := post(t, db, 2, now.Add(time.Minute), func(p *threadmodel.Thread) {
		p.ParentID, p.RootID, p.Type = &root, &root, threadmodel.ThreadTypeReply
	})
	answer := post(t, db, 1, now.Add(2*time.Minute), func(p *threadmodel.Thread) {
		p.ParentID, p.RootID, p.Type = &reply, &root, threadmodel.ThreadTypeReply
	})
	repost := post(t, db, 3, now.Add(3*time.Minute), func(p *threadmodel.Thread) {
		p.OriginalThreadID, p.Type = &answer, threadmodel.ThreadTypeRepost
	})
	other := post(t, db, 1, now, nil)
	for _, user := range []uint{1, 2} {
		must(t, db.Exec("INSERT INTO likes (user_id, thread_id, created_at) VALUES (?, ?, now())", user, root).Error)
		must(t, db.Exec("INSERT INTO bookmarks (user_id, thread_id, created_at) VALUES (?, ?, now())", user, root).Error)
	}
	all := []uint{root, reply, answer, repost}

	check := func(visible bool) {
		t.Helper()
		for viewer := uint(0); viewer <= 3; viewer++ {
			for name, f := range map[string]threadmodel.ListFilter{
				"new": {}, "top": {Sort: threadmodel.ListTop}, "of the author": {AuthorID: 1}, "replies": {ParentID: root},
				"following": {Following: true}, "liked": {LikedByViewer: true}, "saved": {SavedByViewer: true}, "search": {Query: "post"},
			} {
				page, err := repo.List(ctx, viewer, f, "", 50)
				must(t, err)
				if found := slices.ContainsFunc(ids(page), func(id uint) bool { return slices.Contains(all, id) }); found && !visible {
					t.Errorf("viewer %d finds the archived conversation in %s: %v", viewer, name, ids(page))
				}
			}
			seen, err := repo.VisibleIDs(viewer, append([]uint{other}, all...))
			must(t, err)
			if want := map[bool]int{true: 5, false: 1}[visible]; len(seen) != want {
				t.Errorf("viewer %d may open %v, want %d posts", viewer, seen, want)
			}
		}
		page, err := repo.ForYou(ctx, 2, "", 50)
		must(t, err)
		if slices.Contains(ids(page), root) != visible {
			t.Errorf("For you: %v, visible %v", ids(page), visible)
		}
	}
	check(true)
	must(t, repo.Archive(root))
	check(false)

	for viewer, want := range map[uint][]uint{1: {root}, 2: {}} {
		page, err := repo.List(ctx, viewer, threadmodel.ListFilter{Archived: true}, "", 50)
		must(t, err)
		if !slices.Equal(ids(page), want) {
			t.Errorf("archive of %d: %v, want %v", viewer, ids(page), want)
		}
	}
	must(t, repo.Restore(root))
	check(true)
}

func TestArchiveOldPosts(t *testing.T) {
	db, c := testdb.Open(t)
	repo := threadrepo.NewThreadRepository(db, db, c)
	addUsers(t, db, 1, 2)
	must(t, db.Exec("INSERT INTO communities (community_id, user_id, name) VALUES (1, 1, 'c')").Error)
	old := time.Now().AddDate(0, 0, -31)
	plain, back, pinned, rule := post(t, db, 1, old, nil), post(t, db, 1, old, nil), post(t, db, 1, old, nil), post(t, db, 1, old, nil)
	reply := post(t, db, 1, old, func(p *threadmodel.Thread) {
		p.ParentID, p.RootID, p.Type = &pinned, &pinned, threadmodel.ThreadTypeReply
	})
	fresh, foreign := post(t, db, 1, time.Now(), nil), post(t, db, 2, old, nil)
	must(t, db.Exec("INSERT INTO thread_pins (user_id, thread_id, created_at) VALUES (1, ?, now())", pinned).Error)
	must(t, db.Exec("INSERT INTO community_thread_pins (community_id, thread_id, created_at) VALUES (1, ?, now())", rule).Error)
	must(t, repo.Archive(back))
	must(t, repo.Restore(back))

	must(t, repo.ArchiveOld(ctx, 0)) // nobody asked for it yet
	count, err := repo.CountOld(ctx, 1, 30)
	must(t, err)
	if count != 1 {
		t.Errorf("counted %d old posts, want 1", count)
	}
	must(t, db.Exec("UPDATE user_settings SET archive_after_days = 30 WHERE user_id = 1").Error)
	must(t, repo.ArchiveOld(ctx, 0))
	all := []uint{back, pinned, rule, reply, fresh, foreign}
	seen, err := repo.VisibleIDs(2, append(all, plain))
	must(t, err)
	slices.Sort(seen)
	slices.Sort(all)
	if !slices.Equal(seen, all) {
		t.Errorf("visible: %v, want all but %d: %v", seen, plain, all)
	}
}

func TestDayPostEndsAndOnlyItsAuthorKeepsIt(t *testing.T) {
	db, c := testdb.Open(t)
	repo := threadrepo.NewThreadRepository(db, db, c)
	posts := threaduc.NewThreadService(repo, nil, nil, nil, nil, nil, nil, nil, nil, nil)
	addUsers(t, db, 1, 2)
	made, err := posts.Create(ctx, 1, threadsvciface.NewPost{Content: "gone tomorrow", ForADay: true})
	must(t, err)
	id := made.ThreadID

	if _, err := posts.Create(ctx, 2, threadsvciface.NewPost{Content: "me too", ParentID: &id}); err == nil {
		t.Error("a 24-hour post took a public reply")
	}
	if _, err := posts.Create(ctx, 2, threadsvciface.NewPost{Content: "look", QuoteID: &id}); err == nil {
		t.Error("someone else quoted a 24-hour post")
	}
	if posts.Repost(ctx, 2, id) == nil {
		t.Error("someone else reposted a 24-hour post")
	}
	if _, _, _, err := posts.Reactions(ctx, 2, id, "", "", 20); err == nil {
		t.Error("someone else saw who liked a 24-hour post")
	}

	// Archived early, it comes back for the rest of its day only.
	must(t, posts.Archive(id, 1))
	must(t, posts.Restore(id, 1))
	back, err := repo.FindByID(id)
	must(t, err)
	if !back.IsDayPost() || back.IsArchived() || back.ArchivedAt == nil {
		t.Errorf("after Restore: rule %v, archived at %v", back.ArchiveRule, back.ArchivedAt)
	}

	must(t, db.Exec("UPDATE threads SET created_at = created_at - interval '25 hours', archived_at = archived_at - interval '25 hours' WHERE thread_id = ?", id).Error)
	must(t, c.Delete(ctx, infrarepoShared.PostKey(id)))
	for viewer := uint(1); viewer <= 2; viewer++ {
		if seen, err := repo.CanSee(viewer, id); err != nil || seen {
			t.Errorf("viewer %d still sees it: %v", viewer, err)
		}
		if why, err := repo.WhyHidden(viewer, id); err != nil || why == nil || why.Reason != "ended" {
			t.Errorf("viewer %d is told %v, %v", viewer, why, err)
		}
	}
	page, err := repo.List(ctx, 1, threadmodel.ListFilter{Archived: true}, "", 50)
	must(t, err)
	if !slices.Equal(ids(page), []uint{id}) {
		t.Errorf("archive: %v", ids(page))
	}
	if posts.Restore(id, 1) == nil {
		t.Error("a 24-hour post came back after its day")
	}
}
