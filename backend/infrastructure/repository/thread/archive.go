package threadrepo

import (
	"context"
	"database/sql"

	threadmodel "github.com/sunibgram/domain/model/thread"
)

// oldPosts finds the posts t of person s that are older than a number of days. Pinned posts stay,
// and so do posts that their author put back.
func oldPosts(days string) string {
	return `t.user_id = s.user_id AND t.type = 'POST' AND t.archived_at IS NULL AND t.archive_rule IS NULL
	AND t.created_at < now() - make_interval(days => ` + days + `)
	AND NOT EXISTS (SELECT 1 FROM thread_pins p WHERE p.thread_id = t.thread_id)
	AND NOT EXISTS (SELECT 1 FROM community_thread_pins p WHERE p.thread_id = t.thread_id)
	AND NOT EXISTS (SELECT 1 FROM event_thread_pins p WHERE p.thread_id = t.thread_id)`
}

func (r *threadCached) Archive(threadID uint) error {
	return r.setArchive(threadID, "now()", threadmodel.ArchivedByAuthor)
}

// Restore gives a 24-hour post only the rest of its day.
func (r *threadCached) Restore(threadID uint) error {
	return r.setArchive(threadID, "CASE WHEN archive_rule = 'day' THEN created_at + interval '24 hours' END", threadmodel.ArchiveNever)
}

func (r *threadCached) setArchive(threadID uint, at, rule string) error {
	if err := r.db.writeDB.Exec("UPDATE threads SET archived_at = "+at+
		", archive_rule = CASE WHEN archive_rule = 'day' THEN 'day' ELSE ? END WHERE thread_id = ?", rule, threadID).Error; err != nil {
		return err
	}
	r.forget(threadID)
	return nil
}

func (r *threadCached) CountOld(ctx context.Context, userID uint, days int) (int64, error) {
	var count int64
	err := r.db.readDB.WithContext(ctx).Raw(`SELECT count(*) FROM threads t, (SELECT CAST(@user AS bigint) AS user_id) s WHERE `+
		oldPosts("@days"), sql.Named("user", userID), sql.Named("days", days)).Scan(&count).Error
	return count, err
}

func (r *threadCached) ArchiveOld(ctx context.Context, userID uint) error {
	var ids []uint
	if err := r.db.writeDB.WithContext(ctx).Raw(`UPDATE threads t SET archived_at = now(), archive_rule = 'age' FROM user_settings s
		WHERE s.archive_after_days > 0 AND (@user = 0 OR s.user_id = @user) AND `+oldPosts("s.archive_after_days")+`
		RETURNING t.thread_id`, sql.Named("user", userID)).Scan(&ids).Error; err != nil {
		return err
	}
	r.forget(ids...)
	return nil
}
