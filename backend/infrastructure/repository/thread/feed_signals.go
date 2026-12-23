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
		return tx.Exec(`UPDATE threads SET view_count = view_count + 1 WHERE thread_id IN (
			SELECT thread_id FROM threads WHERE thread_id IN ? ORDER BY thread_id FOR NO KEY UPDATE)`, firstTime).Error
	})
}

func (r *threadCached) Hide(viewerID, threadID uint) error {
	return r.db.writeDB.Exec("INSERT INTO post_hidden (user_id, thread_id) VALUES (?, ?) ON CONFLICT DO NOTHING", viewerID, threadID).Error
}

func (r *threadCached) Unhide(viewerID, threadID uint) error {
	return r.db.writeDB.Exec(`DELETE FROM post_hidden WHERE user_id = @v AND thread_id IN (
		SELECT CASE WHEN type = 'REPOST' THEN original_thread_id ELSE thread_id END FROM threads WHERE thread_id = @t)`,
		sql.Named("v", viewerID), sql.Named("t", threadID)).Error
}
