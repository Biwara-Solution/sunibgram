package threadrepo

import (
	"context"
	"database/sql"
	"encoding/json"

	"gorm.io/gorm"

	threadmodel "github.com/sunibgram/domain/model/thread"
)

// MarkSeen saves which posts were on screen and for how long. A repost counts as the post behind
// it. The author's own look does not count.
func (r *threadCached) MarkSeen(ctx context.Context, viewerID uint, seen []threadmodel.SeenPost) error {
	posts, err := json.Marshal(seen)
	if err != nil {
		return err
	}
	return r.db.writeDB.WithContext(ctx).Transaction(func(tx *gorm.DB) error {
		// Everybody sees the same new posts, so their rows are free again as soon as possible: this
		// does not wait for the disk. A crash can lose the views of the last moment.
		if err := tx.Exec("SET LOCAL synchronous_commit = off").Error; err != nil {
			return err
		}
		var firstTime []uint
		if err := tx.Raw(`
			WITH saved AS (
				INSERT INTO post_seen (user_id, thread_id, seconds)
				SELECT @v, p.thread_id, LEAST(600, sum(i.seconds))
				FROM json_to_recordset(CAST(@posts AS json)) AS i(id bigint, seconds integer)
				JOIN threads t ON t.thread_id = i.id
				JOIN threads p ON p.thread_id = CASE WHEN t.type = 'REPOST' THEN t.original_thread_id ELSE t.thread_id END
				WHERE p.user_id <> @v
				GROUP BY p.thread_id ORDER BY p.thread_id
				ON CONFLICT (user_id, thread_id) DO UPDATE SET
					times = LEAST(post_seen.times + 1, 100),
					seconds = LEAST(post_seen.seconds + excluded.seconds, 3600),
					seen_at = now()
				RETURNING thread_id, times
			)
			SELECT thread_id FROM saved WHERE times = 1`,
			sql.Named("v", viewerID), sql.Named("posts", string(posts))).Scan(&firstTime).Error; err != nil {
			return err
		}
		if len(firstTime) == 0 {
			return nil
		}
		// Locked in one order, so two students who saw the same posts never wait for each other.
		return tx.Exec(`
			WITH counted AS (
				UPDATE threads SET view_count = view_count + 1 WHERE thread_id IN (
					SELECT thread_id FROM threads WHERE thread_id IN @first ORDER BY thread_id FOR NO KEY UPDATE)
			)
			INSERT INTO post_views (thread_id, day, place, author_id, views)
			SELECT p.thread_id, CAST(now() AT TIME ZONE 'Asia/Jakarta' AS date), min(i."from"), p.user_id, 1
			FROM json_to_recordset(CAST(@posts AS json)) AS i(id bigint, "from" text)
			JOIN threads t ON t.thread_id = i.id
			JOIN threads p ON p.thread_id = CASE WHEN t.type = 'REPOST' THEN t.original_thread_id ELSE t.thread_id END
			WHERE p.thread_id IN @first
			GROUP BY p.thread_id ORDER BY p.thread_id
			ON CONFLICT (thread_id, day, place) DO UPDATE SET views = post_views.views + 1`,
			sql.Named("posts", string(posts)), sql.Named("first", firstTime)).Error
	})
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
