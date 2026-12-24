package threadrepo

import (
	"context"
	"database/sql"
	"encoding/json"

	"gorm.io/gorm"

	threadmodel "github.com/sunibgram/domain/model/thread"
)

// MarkSeen saves which posts were on screen and for how long. A repost counts as the post behind
// it. The author's own look does not count. CountViews adds the first views to the counters later.
func (r *threadCached) MarkSeen(ctx context.Context, viewerID uint, seen []threadmodel.SeenPost) error {
	posts, err := json.Marshal(seen)
	if err != nil {
		return err
	}
	return r.db.writeDB.WithContext(ctx).Transaction(func(tx *gorm.DB) error {
		// Does not wait for the disk. A crash can lose the views of the last moment.
		if err := tx.Exec("SET LOCAL synchronous_commit = off").Error; err != nil {
			return err
		}
		return tx.Exec(`
			WITH looked AS (
				SELECT p.thread_id, sum(i.seconds) AS seconds, min(i."from") AS place
				FROM json_to_recordset(CAST(@posts AS json)) AS i(id bigint, seconds integer, "from" text)
				JOIN threads t ON t.thread_id = i.id
				JOIN threads p ON p.thread_id = CASE WHEN t.type = 'REPOST' THEN t.original_thread_id ELSE t.thread_id END
				WHERE p.user_id <> @v
				GROUP BY p.thread_id
			), saved AS (
				INSERT INTO post_seen (user_id, thread_id, seconds)
				SELECT @v, thread_id, LEAST(600, seconds) FROM looked ORDER BY thread_id
				ON CONFLICT (user_id, thread_id) DO UPDATE SET
					times = LEAST(post_seen.times + 1, 100),
					seconds = LEAST(post_seen.seconds + excluded.seconds, 3600),
					seen_at = now()
				RETURNING thread_id, times
			)
			INSERT INTO new_views (thread_id, day, place)
			SELECT thread_id, CAST(now() AT TIME ZONE 'Asia/Jakarta' AS date), place
			FROM saved JOIN looked USING (thread_id) WHERE times = 1`,
			sql.Named("v", viewerID), sql.Named("posts", string(posts))).Error
	})
}

// CountViews adds the new views to the counters of the posts and to the days in Insights.
func (r *threadCached) CountViews(ctx context.Context) error {
	return r.db.writeDB.WithContext(ctx).Exec(`
		WITH taken AS (
			DELETE FROM new_views RETURNING thread_id, day, place
		), posts AS (
			SELECT t.thread_id, t.user_id FROM threads t
			WHERE t.thread_id IN (SELECT thread_id FROM taken) ORDER BY t.thread_id FOR NO KEY UPDATE
		), counted AS (
			UPDATE threads t SET view_count = t.view_count + n.views
			FROM (SELECT thread_id, count(*) AS views FROM taken JOIN posts USING (thread_id) GROUP BY thread_id) n
			WHERE t.thread_id = n.thread_id
		)
		INSERT INTO post_views (thread_id, day, place, author_id, views)
		SELECT thread_id, day, place, user_id, count(*) FROM taken JOIN posts USING (thread_id)
		GROUP BY thread_id, day, place, user_id
		ON CONFLICT (thread_id, day, place) DO UPDATE SET views = post_views.views + excluded.views`).Error
}

// MarkVisit keeps what the person did in their row of post_seen. A row of someone who only opened
// the post by its link has 0 times, so it does not count as a view in the feed.
func (r *threadCached) MarkVisit(ctx context.Context, viewerID, threadID uint, followed bool) error {
	did, count, allowed := "opened_profile", "profile_visits", ""
	if followed {
		did, count = "followed", "follows_from"
		allowed = " AND EXISTS (SELECT 1 FROM user_relationships r WHERE r.follower_id = @v AND r.following_id = p.user_id)"
	}
	return r.db.writeDB.WithContext(ctx).Exec(`
		WITH marked AS (
			INSERT INTO post_seen (user_id, thread_id, times, `+did+`)
			SELECT @v, p.thread_id, 0, true
			FROM threads t JOIN threads p ON p.thread_id = CASE WHEN t.type = 'REPOST' THEN t.original_thread_id ELSE t.thread_id END
			WHERE t.thread_id = @t AND p.user_id <> @v`+allowed+`
			ON CONFLICT (user_id, thread_id) DO UPDATE SET `+did+` = true WHERE NOT post_seen.`+did+`
			RETURNING thread_id
		)
		UPDATE threads SET `+count+` = `+count+` + 1 WHERE thread_id IN (SELECT thread_id FROM marked)`,
		sql.Named("v", viewerID), sql.Named("t", threadID)).Error
}

func (r *threadCached) Hide(viewerID, threadID uint) error {
	return r.db.writeDB.Exec("INSERT INTO post_hidden (user_id, thread_id) VALUES (?, ?) ON CONFLICT DO NOTHING", viewerID, threadID).Error
}

func (r *threadCached) Unhide(viewerID, threadID uint) error {
	return r.db.writeDB.Exec(`DELETE FROM post_hidden WHERE user_id = @v AND thread_id IN (
		SELECT CASE WHEN type = 'REPOST' THEN original_thread_id ELSE thread_id END FROM threads WHERE thread_id = @t)`,
		sql.Named("v", viewerID), sql.Named("t", threadID)).Error
}
