package ownfeedrepo_test

import (
	"context"
	"slices"
	"testing"
	"time"

	ownfeeduc "github.com/sunibgram/application/usecase/own_feed"
	ownfeedmodel "github.com/sunibgram/domain/model/own_feed"
	ownfeedrepo "github.com/sunibgram/infrastructure/repository/own_feed"
	threadrepo "github.com/sunibgram/infrastructure/repository/thread"
	userrepo "github.com/sunibgram/infrastructure/repository/user"
	"github.com/sunibgram/infrastructure/testdb"
)

func TestOwnFeeds(t *testing.T) {
	db, c := testdb.Open(t)
	must := func(err error) {
		t.Helper()
		if err != nil {
			t.Fatal(err)
		}
	}
	refused := func(what string, err error) {
		t.Helper()
		if err == nil {
			t.Error(what + " was allowed")
		}
	}
	for _, q := range []string{
		"INSERT INTO users (user_id, name, user_name, email, password, role_id) SELECT i, 'P', 'p' || i, i || '@test', '', (SELECT min(role_id) FROM roles) FROM generate_series(1, 5) i",
		"INSERT INTO user_settings (user_id, is_private) SELECT i, i = 4 FROM generate_series(1, 5) i ON CONFLICT (user_id) DO UPDATE SET is_private = EXCLUDED.is_private",
		"INSERT INTO user_blocks (blocker_id, blocked_id) VALUES (5, 1)",
		`INSERT INTO threads (thread_id, user_id, type, content, created_at) SELECT n, u, 'POST', body, now() - make_interval(mins => 60 - n) FROM (VALUES
			(1, 2, 'The LAB is open'), (2, 2, 'A label for my collaborators'), (3, 2, '#lab at nine'), (4, 3, 'Nothing about it'),
			(5, 4, 'private lab'), (6, 2, 'I passed c++!'), (7, 5, 'lab by someone who blocked you'), (8, 2, 'cost of a.b'), (9, 2, E'Notes\n[Lab]: \\lab\\')) p (n, u, body)`,
	} {
		must(db.Exec(q).Error)
	}
	feeds := ownfeeduc.NewOwnFeedService(ownfeedrepo.NewOwnFeedRepository(db, db), threadrepo.NewThreadRepository(db, db, c), userrepo.NewUserRepository(db, db, c))
	shows := func(viewer, feed uint, want ...uint) {
		t.Helper()
		// One post per page, so the pages are checked as well.
		var got []uint
		for cursor := ""; ; {
			page, err := feeds.Posts(context.Background(), viewer, feed, cursor, 1)
			must(err)
			for _, post := range page.Threads {
				got = append(got, post.ThreadID)
			}
			if cursor = page.NextCursor; cursor == "" {
				break
			}
		}
		if !slices.Equal(got, want) {
			t.Errorf("viewer %d, feed %d: want posts %v, got %v", viewer, feed, want, got)
		}
	}
	made := func(feed ownfeedmodel.Feed) uint {
		t.Helper()
		must(feeds.Save(&feed))
		return feed.FeedID
	}

	lab := made(ownfeedmodel.Feed{UserID: 1, Name: "  Lab   reports ", Topics: []string{"#Lab", "lab", "C++", " "}, PeopleIDs: []uint{3, 5, 99}})
	shows(1, lab, 9, 6, 4, 3, 1)
	shows(1, made(ownfeedmodel.Feed{UserID: 1, Name: "Dots", Topics: []string{"a.b"}}), 8)
	shows(1, made(ownfeedmodel.Feed{UserID: 1, Name: "People", PeopleIDs: []uint{3}}), 4)
	feed, people, err := feeds.Get(1, lab)
	must(err)
	if feed.Name != "Lab reports" || !slices.Equal(feed.Topics, []string{"lab", "c++"}) || len(people) != 1 || people[0].UserID != 3 {
		t.Errorf("saved as %+v with %d people", feed, len(people))
	}

	refused("an empty feed", feeds.Save(&ownfeedmodel.Feed{UserID: 1, Name: "Empty", Topics: []string{"#"}}))
	refused("a feed without a name", feeds.Save(&ownfeedmodel.Feed{UserID: 1, Name: " ", Topics: []string{"aa"}}))
	refused("a topic of one letter", feeds.Save(&ownfeedmodel.Feed{UserID: 1, Name: "C", Topics: []string{"c"}}))
	refused("six topics", feeds.Save(&ownfeedmodel.Feed{UserID: 1, Name: "Six", Topics: []string{"aa", "bb", "cc", "dd", "ee", "ff"}}))
	if err := feeds.Save(&ownfeedmodel.Feed{UserID: 1, Name: "LAB reports", Topics: []string{"xx"}}); err == nil || err.Error() != "feed name already exists" {
		t.Errorf("the same name twice: %v", err)
	}

	// Nobody else opens it until it is shared, and then only the owner changes it.
	_, _, err = feeds.Get(2, lab)
	refused("opening a feed that is not shared", err)
	_, err = feeds.Posts(context.Background(), 2, lab, "", 20)
	refused("reading a feed that is not shared", err)
	refused("adding a feed that is not shared", feeds.SetAdded(2, lab, true))
	must(feeds.Save(&ownfeedmodel.Feed{FeedID: lab, UserID: 1, Name: "Lab reports", Topics: []string{"lab"}, PeopleIDs: []uint{3}, IsPublic: true}))
	if _, people, err = feeds.Get(2, lab); err != nil || people != nil {
		t.Errorf("a shared feed: %v, names shown: %v", err, people)
	}
	refused("changing someone else's feed", feeds.Save(&ownfeedmodel.Feed{FeedID: lab, UserID: 2, Name: "Mine", Topics: []string{"xx"}}))
	refused("deleting someone else's feed", feeds.Delete(2, lab))
	_, _, err = feeds.Get(5, lab)
	refused("opening the feed of someone they blocked", err)
	shows(4, lab, 9, 7, 5, 4, 3, 1) // each reader sees what they may see

	must(feeds.SetAdded(2, lab, true))
	must(feeds.SetOrder(2, []string{"faculty", "7", "following"}))
	list, order, err := feeds.List(2)
	must(err)
	if len(list) != 1 || !list[0].Added || list[0].OwnerName != "p1" || !slices.Equal(order, []string{"faculty", "7", "following"}) {
		t.Errorf("list %+v, order %v", list, order)
	}
	must(feeds.SetAdded(2, lab, false))
	if list, _, err = feeds.List(2); err != nil || len(list) != 0 {
		t.Errorf("still in the list after removing it: %v %v", list, err)
	}

	for i := range ownfeedmodel.MaxPerUser {
		must(feeds.Save(&ownfeedmodel.Feed{UserID: 3, Name: time.Duration(i).String(), Topics: []string{"xx"}}))
	}
	refused("feed 21", feeds.Save(&ownfeedmodel.Feed{UserID: 3, Name: "One more", Topics: []string{"xx"}}))
	refused("adding feed 21", feeds.SetAdded(3, lab, true))
	must(feeds.Delete(1, lab))
}
