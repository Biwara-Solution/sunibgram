package insightrepo

import (
	"context"
	"database/sql"
	"time"

	"golang.org/x/sync/errgroup"
	"gorm.io/gorm"

	insightmodel "github.com/sunibgram/domain/model/insight"
	insightrepoiface "github.com/sunibgram/domain/repository/insight"
)

type insightRepository struct {
	readDB *gorm.DB
}

func NewInsightRepository(readDB *gorm.DB) insightrepoiface.IInsightRepository {
	return &insightRepository{readDB: readDB}
}

// Views are counted since the migration that made the table. A day begins at midnight in Jakarta.
const (
	countedSinceSQL = `(SELECT applied_at FROM schema_migrations WHERE name = 'sql/0022_insights.sql')`
	todaySQL        = `CAST(now() AT TIME ZONE 'Asia/Jakarta' AS date)`
	startSQL        = `(` + todaySQL + ` - CAST(@days AS integer) + 1)`
	startTimeSQL    = `(CAST(` + startSQL + ` AS timestamp) AT TIME ZONE 'Asia/Jakarta')`
)

func (r *insightRepository) Summary(ctx context.Context, userID uint, days int) (*insightmodel.Summary, error) {
	out := &insightmodel.Summary{Places: map[string]int{}}
	var places []struct {
		Place       string
		Views, Past int
	}
	var since struct {
		CountedSince time.Time
		InPeriod     bool
		InBoth       bool
		HasPosts     bool
	}
	g, ctx := errgroup.WithContext(ctx)
	g.SetLimit(3) // One page must not take many connections from the pool.
	read := func(into any, query string) {
		g.Go(func() error {
			return r.readDB.WithContext(ctx).Raw(query, sql.Named("u", userID), sql.Named("days", days)).Scan(into).Error
		})
	}
	read(&since, `SELECT s.counted_since, s.counted_since > `+startTimeSQL+` AS in_period,
			s.counted_since > `+startTimeSQL+` - make_interval(days => CAST(@days AS integer)) AS in_both,
			EXISTS (SELECT 1 FROM threads WHERE user_id = @u AND type <> 'REPOST') AS has_posts
		FROM (SELECT `+countedSinceSQL+` AS counted_since) s`)
	read(&places, `SELECT place, COALESCE(sum(views) FILTER (WHERE day >= `+startSQL+`), 0) AS views,
			COALESCE(sum(views) FILTER (WHERE day < `+startSQL+`), 0) AS past
		FROM post_views WHERE author_id = @u AND day >= `+startSQL+` - CAST(@days AS integer) GROUP BY place`)
	read(&out.MostViewed, `SELECT t.thread_id, t.content, t.created_at, top.views FROM (
			SELECT thread_id, sum(views) AS views FROM post_views WHERE author_id = @u AND day >= `+startSQL+`
			GROUP BY thread_id ORDER BY views DESC, thread_id DESC LIMIT 3) top
		JOIN threads t ON t.thread_id = top.thread_id ORDER BY top.views DESC, t.thread_id DESC`)
	read(&out.Repliers, `SELECT count(DISTINCT r.user_id) FROM threads t JOIN threads r ON r.parent_id = t.thread_id
		WHERE t.user_id = @u AND r.user_id <> @u AND r.created_at >= `+startTimeSQL)
	read(&out.Likes, `SELECT count(*) FROM threads t JOIN likes l ON l.thread_id = t.thread_id
		WHERE t.user_id = @u AND l.user_id <> @u AND l.created_at >= `+startTimeSQL)
	read(&out.Reposts, `SELECT count(*) FROM threads t JOIN threads r ON r.original_thread_id = t.thread_id
		WHERE t.user_id = @u AND r.user_id <> @u AND r.created_at >= `+startTimeSQL)
	read(&out.NewFollowers, `SELECT count(*) FROM user_relationships WHERE following_id = @u AND created_at >= `+startTimeSQL)
	if err := g.Wait(); err != nil {
		return nil, err
	}

	past := 0
	for _, p := range places {
		if p.Views > 0 {
			out.Places[p.Place] = p.Views
		}
		out.Views += p.Views
		past += p.Past
	}
	out.HasPosts = since.HasPosts
	if since.InPeriod {
		out.CountedSince = &since.CountedSince
	}
	if !since.InBoth {
		out.ViewsBefore = &past
	}
	return out, nil
}

func (r *insightRepository) Post(ctx context.Context, threadID uint) (*insightmodel.Post, error) {
	var out insightmodel.Post
	err := r.readDB.WithContext(ctx).Raw(`SELECT t.profile_visits, t.follows_from AS follows,
			COALESCE((SELECT sum(views) FROM post_views WHERE thread_id = t.thread_id), 0) AS views,
			CASE WHEN t.created_at < s.counted_since THEN s.counted_since END AS counted_since
		FROM threads t, (SELECT `+countedSinceSQL+` AS counted_since) s WHERE t.thread_id = ?`, threadID).Scan(&out).Error
	return &out, err
}
