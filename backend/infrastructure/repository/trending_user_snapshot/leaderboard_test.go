package trendingusersnapshotrepo_test

import (
	"context"
	"testing"
	"time"

	trendingusersnapshotmodel "github.com/sunibgram/domain/model/trending_user_snapshot"
	trendingthreadrepo "github.com/sunibgram/infrastructure/repository/trending_thread"
	trendinguserrepo "github.com/sunibgram/infrastructure/repository/trending_user"
	trendingusersnapshotrepo "github.com/sunibgram/infrastructure/repository/trending_user_snapshot"
	"github.com/sunibgram/infrastructure/testdb"
)

func TestLeaderboard(t *testing.T) {
	db, c := testdb.Open(t)
	ctx := context.Background()
	const people = 6000 // more than one INSERT can hold
	for _, q := range []string{
		`INSERT INTO users (user_id, name, user_name, email, password, role_id)
			SELECT i, 'x', 'u' || i, 'u' || i || '@binus.ac.id', 'x', (SELECT role_id FROM roles WHERE name = 'user') FROM generate_series(1, 6000) i`,
		`INSERT INTO threads (thread_id, user_id, content, type, created_at) VALUES (1, 1, 'post', 'POST', now())`,
		`INSERT INTO threads (thread_id, user_id, original_thread_id, content, type, created_at) VALUES (2, 2, 1, '', 'REPOST', now()), (3, 3, 1, '', 'REPOST', now() - interval '8 days')`,
	} {
		if err := db.Exec(q).Error; err != nil {
			t.Fatal(err)
		}
	}
	scores, err := trendinguserrepo.NewTrendingUserRepository(db, c).ComputeAllWeeklyScores(ctx)
	if err != nil {
		t.Fatal(err)
	}
	if len(scores) == 0 || scores[0].UserID != 1 || scores[0].RepostsIn != 1 {
		t.Errorf("one repost this week counts for its author: %+v", scores)
	}
	page, err := trendinguserrepo.NewTrendingUserRepository(db, c).GetWeeklyTrending(ctx, 1, 1, 5)
	if err != nil || page.Total != 2 || len(page.Users) != 2 {
		t.Errorf("weekly page: %+v %v", page, err)
	}
	if _, err := trendingthreadrepo.NewTrendingThreadRepository(db, c).GetTopWeekly(ctx, 1, 5); err != nil {
		t.Error(err)
	}

	rows := make([]trendingusersnapshotmodel.TrendingUserSnapshot, people)
	for i := range rows {
		rows[i] = trendingusersnapshotmodel.TrendingUserSnapshot{UserID: uint(i + 1), Rank: i + 1}
	}
	snapshots := trendingusersnapshotrepo.NewTrendingUserSnapshotRepository(db, db, c)
	for range 2 { // saving the same week again changes it, it does not add rows
		for i := range rows {
			rows[i].SnapshotID = 0
		}
		if err := snapshots.UpsertWeek(ctx, time.Now(), rows); err != nil {
			t.Fatal(err)
		}
	}
	var saved int64
	db.Raw("SELECT count(*) FROM trending_user_snapshots").Scan(&saved)
	if saved != people {
		t.Errorf("%d rows saved, want %d", saved, people)
	}
}
