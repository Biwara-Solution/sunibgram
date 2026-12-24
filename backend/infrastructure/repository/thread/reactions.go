package threadrepo

import (
	"context"
	"database/sql"
	"strings"

	threadmodel "github.com/sunibgram/domain/model/thread"
	infrarepoShared "github.com/sunibgram/infrastructure/repository/_shared"
)

// A private account shows only to its followers, and to the author, who got a notice about it.
var reactionsSQL = `
	SELECT who.user_id, bool_or(who.liked) AS liked, bool_or(NOT who.liked) AS reposted
	FROM (
		SELECT user_id, created_at, true AS liked FROM likes WHERE thread_id = @id AND @kind <> 'reposts'
		UNION ALL
		SELECT user_id, created_at, false FROM threads WHERE original_thread_id = @id AND type = 'REPOST' AND @kind <> 'likes'
	) who
	WHERE ` + strings.ReplaceAll(authorVisibleSQL, "T.", "who.") + `
		OR EXISTS (SELECT 1 FROM threads t WHERE t.thread_id = @id AND t.user_id = @v)
		AND NOT EXISTS (SELECT 1 FROM user_blocks b
			WHERE (b.blocker_id = @v AND b.blocked_id = who.user_id) OR (b.blocker_id = who.user_id AND b.blocked_id = @v))
		AND ` + infrarepoShared.NotLeaving("who.user_id") + `
	GROUP BY who.user_id
	ORDER BY max(who.created_at) DESC, who.user_id DESC
	LIMIT @limit OFFSET @offset`

// Reactions lists who liked or reposted a post, newest first. Kind is likes, reposts, or empty for both.
func (r *threadCached) Reactions(ctx context.Context, viewerID, threadID uint, kind string, page, limit int) ([]threadmodel.Reaction, error) {
	var reactions []threadmodel.Reaction
	err := r.db.readDB.WithContext(ctx).Raw(reactionsSQL,
		sql.Named("v", viewerID), sql.Named("id", threadID), sql.Named("kind", kind),
		sql.Named("limit", limit), sql.Named("offset", (page-1)*limit)).Scan(&reactions).Error
	return reactions, err
}

// CountQuotes counts the quotes of a post that the viewer may see.
func (r *threadCached) CountQuotes(ctx context.Context, viewerID, threadID uint) (int64, error) {
	q, _, err := r.listQuery(ctx, viewerID, threadmodel.ListFilter{QuoteOf: threadID})
	if err != nil {
		return 0, err
	}
	var count int64
	err = onlyVisible(q, viewerID).Count(&count).Error
	return count, err
}
