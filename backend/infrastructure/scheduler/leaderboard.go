package scheduler

import (
	"context"
	"log"
	"time"

	trendingusersnapshotmodel "github.com/sunibgram/domain/model/trending_user_snapshot"
	trendinguserrepoiface "github.com/sunibgram/domain/repository/trending_user"
	trendingusersnapshotrepoiface "github.com/sunibgram/domain/repository/trending_user_snapshot"
)

// Leaderboard keeps the scores of the week that just ended.
func Leaderboard(scores trendinguserrepoiface.ITrendingUserRepository, snapshots trendingusersnapshotrepoiface.ITrendingUserSnapshotRepository) Job {
	return Job{Name: "weekly leaderboard", Period: Weekly, Run: func(ctx context.Context) error {
		// The scores count the last seven days, so a late run would save another week under this date.
		if late := time.Since(Weekly(time.Now())); late > time.Hour {
			log.Printf("weekly leaderboard skipped: %s late", late.Round(time.Minute))
			return nil
		}
		return saveLeaderboard(ctx, scores, snapshots, Weekly(time.Now()).AddDate(0, 0, -7))
	}}
}

func saveLeaderboard(ctx context.Context, trending trendinguserrepoiface.ITrendingUserRepository, snapshots trendingusersnapshotrepoiface.ITrendingUserSnapshotRepository, weekStart time.Time) error {
	scores, err := trending.ComputeAllWeeklyScores(ctx)
	if err != nil {
		return err
	}
	rows := make([]trendingusersnapshotmodel.TrendingUserSnapshot, len(scores))
	for i, s := range scores {
		rows[i] = trendingusersnapshotmodel.TrendingUserSnapshot{
			UserID:       s.UserID,
			Rank:         i + 1,
			Score:        s.Score,
			LikesIn:      s.LikesIn,
			CommentsIn:   s.CommentsIn,
			BookmarksIn:  s.BookmarksIn,
			RepostsIn:    s.RepostsIn,
			ThreadCount:  s.ThreadCount,
			LikesOut:     s.LikesOut,
			CommentsOut:  s.CommentsOut,
			BookmarksOut: s.BookmarksOut,
			PostsOut:     s.PostsOut,
		}
	}
	return snapshots.UpsertWeek(ctx, weekStart, rows)
}
