package threadrepo

import (
	"context"
	"database/sql"
	"strings"
	"time"

	threadmodel "github.com/sunibgram/domain/model/thread"
	infrarepoShared "github.com/sunibgram/infrastructure/repository/_shared"
)

// A private account shows only to its followers, and to the author, who got a notice about it.
var reactionsSQL = `
	SELECT who.user_id, bool_or(who.liked) AS liked, bool_or(NOT who.liked) AS reposted, max(who.created_at) AS at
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
	HAVING CAST(@after AS timestamptz) IS NULL OR (max(who.created_at), who.user_id) < (CAST(@after AS timestamptz), CAST(@last AS bigint))
	ORDER BY max(who.created_at) DESC, who.user_id DESC
	LIMIT @limit`

// Reactions lists who liked or reposted a post, newest first. Kind is likes, reposts, or empty for both.
func (r *threadCached) Reactions(ctx context.Context, viewerID, threadID uint, kind, cursor string, limit int) (reactions []threadmodel.Reaction, next string, err error) {
	var after *time.Time
	var last uint
	if cursor != "" {
		at, id, err := infrarepoShared.DecodeCursor(cursor)
		if err != nil {
			return nil, "", errInvalidCursor
		}
		after, last = &at, id
	}
	err = r.db.readDB.WithContext(ctx).Raw(reactionsSQL,
		sql.Named("v", viewerID), sql.Named("id", threadID), sql.Named("kind", kind),
		sql.Named("limit", limit), sql.Named("after", after), sql.Named("last", last)).Scan(&reactions).Error
	if err == nil && len(reactions) == limit {
		next = infrarepoShared.EncodeCursor(reactions[limit-1].At, reactions[limit-1].UserID)
	}
	return reactions, next, err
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
