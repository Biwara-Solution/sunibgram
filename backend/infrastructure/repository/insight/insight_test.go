package insightrepo_test

import (
	"context"
	"testing"

	insightuc "github.com/sunibgram/application/usecase/insight"
	threadmodel "github.com/sunibgram/domain/model/thread"
	insightrepo "github.com/sunibgram/infrastructure/repository/insight"
	threadrepo "github.com/sunibgram/infrastructure/repository/thread"
	"github.com/sunibgram/infrastructure/testdb"
)

func TestInsights(t *testing.T) {
	db, c := testdb.Open(t)
	ctx := context.Background()
	must := func(err error) {
		t.Helper()
		if err != nil {
			t.Fatal(err)
		}
	}
	run := func(query string) {
		t.Helper()
		must(db.Exec(query).Error)
	}
	run("INSERT INTO users (user_id, name, user_name, email, password, role_id) SELECT i, 'P', 'p' || i, i || '@test', '', (SELECT min(role_id) FROM roles) FROM generate_series(1, 6) i")
	run(`INSERT INTO threads (thread_id, user_id, type, content, parent_id, original_thread_id, created_at) VALUES
		(1, 1, 'POST', 'First', NULL, NULL, now() - interval '2 days'), (2, 1, 'POST', 'Second', NULL, NULL, now() - interval '1 hour'),
		(3, 2, 'REPOST', '', NULL, 1, now()), (4, 3, 'POST', 'A quote', NULL, 1, now()), (5, 1, 'REPOST', '', NULL, 2, now()),
		(6, 2, 'REPLY', 'Yes', 1, NULL, now()), (7, 2, 'REPLY', 'And yes', 1, NULL, now()), (8, 1, 'REPLY', 'Thanks', 1, NULL, now()),
		(9, 3, 'REPLY', 'Late', 1, NULL, now() - interval '40 days')`)
	run("INSERT INTO likes (user_id, thread_id, created_at) VALUES (2, 1, now()), (3, 2, now()), (1, 1, now()), (4, 1, now() - interval '40 days')")
	run("INSERT INTO user_relationships (follower_id, following_id, created_at) VALUES (2, 1, now()), (3, 1, now() - interval '40 days')")
	threads := threadrepo.NewThreadRepository(db, db, c)
	insights := insightuc.NewInsightService(insightrepo.NewInsightRepository(db), threads)

	see := func(viewer uint, from threadmodel.ViewPlace, ids ...uint) {
		t.Helper()
		var seen []threadmodel.SeenPost
		for _, id := range ids {
			seen = append(seen, threadmodel.SeenPost{ID: id, Seconds: 3, From: from})
		}
		must(threads.MarkSeen(ctx, viewer, seen))
		must(threads.CountViews(ctx))
	}
	see(2, threadmodel.PlaceForYou, 1, 2)
	see(2, threadmodel.PlaceProfile, 1) // The second time does not count.
	see(3, threadmodel.PlaceSearch, 3)  // A repost counts for the post behind it.
	see(4, threadmodel.PlaceForYou, 1)
	see(1, threadmodel.PlaceProfile, 1, 2) // The author does not count.
	run("INSERT INTO post_views (thread_id, day, place, author_id, views) VALUES (1, current_date - 40, 'following', 1, 9)")

	got, err := insights.Summary(ctx, 1, 30)
	must(err)
	if got.Views != 4 || got.Places["for_you"] != 3 || got.Places["search"] != 1 || len(got.Places) != 2 {
		t.Errorf("views %d from %v, want 4: 3 for_you, 1 search", got.Views, got.Places)
	}
	if got.Repliers != 1 || got.Likes != 2 || got.Reposts != 2 || got.NewFollowers != 1 || !got.HasPosts {
		t.Errorf("repliers %d, likes %d, reposts %d, followers %d; want 1, 2, 2, 1", got.Repliers, got.Likes, got.Reposts, got.NewFollowers)
	}
	if len(got.MostViewed) != 2 || got.MostViewed[0].ThreadID != 1 || got.MostViewed[0].Views != 3 || got.MostViewed[1].Content != "Second" {
		t.Errorf("most viewed: %+v", got.MostViewed)
	}
	// Counting began today, so the days before are not comparable.
	if got.CountedSince == nil || got.ViewsBefore != nil {
		t.Errorf("counting began today: since %v, before %v", got.CountedSince, got.ViewsBefore)
	}
	run("UPDATE schema_migrations SET applied_at = now() - interval '45 days' WHERE name = 'sql/0022_insights.sql'")
	if got, err = insights.Summary(ctx, 1, 30); err != nil || got.CountedSince != nil || got.ViewsBefore != nil {
		t.Errorf("half of the days before were counted: since %v, before %v, %v", got.CountedSince, got.ViewsBefore, err)
	}
	run("UPDATE schema_migrations SET applied_at = now() - interval '90 days' WHERE name = 'sql/0022_insights.sql'")
	if got, err = insights.Summary(ctx, 1, 30); err != nil || got.ViewsBefore == nil || *got.ViewsBefore != 9 {
		t.Errorf("views before: %v, %v; want 9", got.ViewsBefore, err)
	}
	if got, err = insights.Summary(ctx, 6, 7); err != nil || got.HasPosts || got.Views != 0 {
		t.Errorf("someone without posts: %+v, %v", got, err)
	}
	if _, err = insights.Summary(ctx, 1, 365); err == nil {
		t.Error("365 days were allowed")
	}

	// One post: each person counts once, a follow only when it is real, and the author never.
	for range 2 {
		must(threads.MarkVisit(ctx, 2, 1, false))
		must(threads.MarkVisit(ctx, 5, 3, false)) // Opened by its link, not seen in a feed.
		must(threads.MarkVisit(ctx, 2, 1, true))
		must(threads.MarkVisit(ctx, 4, 1, true)) // Does not follow.
		must(threads.MarkVisit(ctx, 1, 1, false))
	}
	see(5, threadmodel.PlaceOther, 1) // A visit before the first view does not hide that view.
	post, err := insights.Post(ctx, 1, 1)
	must(err)
	if post.ProfileVisits != 2 || post.Follows != 1 || post.Views != 13 || post.CountedSince != nil {
		t.Errorf("post: %+v, want 2 visits, 1 follow, 13 views", post)
	}
	run("UPDATE schema_migrations SET applied_at = now() - interval '1 day' WHERE name = 'sql/0022_insights.sql'")
	if post, err = insights.Post(ctx, 1, 1); err != nil || post.CountedSince == nil {
		t.Errorf("a post older than counting must say so: %+v, %v", post, err)
	}
	if _, err = insights.Post(ctx, 2, 1); err == nil || err.Error() != "forbidden" {
		t.Errorf("someone else's post: %v, want forbidden", err)
	}
}
