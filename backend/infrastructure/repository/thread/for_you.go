package threadrepo

import (
	"context"
	"crypto/rand"
	"database/sql"
	"encoding/hex"
	"fmt"
	"strconv"
	"strings"
	"time"

	threadmodel "github.com/sunibgram/domain/model/thread"
)

const (
	forYouVisitTTL = 30 * time.Minute
	newCountTTL    = 15 * time.Second
	newCountMax    = 100
)

// Every source is small and newest or best first, so the cost does not grow with the number of
// posts in the database.
var forYouPoolSQL = func() string {
	const columns = `SELECT threads.thread_id, threads.user_id, threads.created_at, threads.feed_score, threads.original_thread_id`
	const recent = ` AND threads.created_at > @since AND (threads.parent_id IS NULL OR threads.like_count + threads.repost_count + threads.comment_count > 0) AND `
	visible := threadVisibleSQL + ` AND ` + parentVisibleSQL
	source := func(name, from, where, order string, limit int) string {
		return fmt.Sprintf(`(%s, '%s' AS source FROM %s WHERE %s%s%s ORDER BY %s LIMIT %d)`, columns, name, from, where, recent, visible, order, limit)
	}
	// Reads the newest posts of each person or community through the index, so posts by everyone
	// else are never looked at.
	each := func(owners, column string, limit int) string {
		return fmt.Sprintf(`(%s) owner(id) CROSS JOIN LATERAL (SELECT * FROM threads t WHERE t.%s = owner.id AND t.created_at > @since ORDER BY t.created_at DESC, t.thread_id DESC LIMIT %d) threads`, owners, column, limit)
	}
	newest := `threads.created_at DESC, threads.thread_id DESC`
	return `SELECT pool.*, COALESCE(src.feed_score, pool.feed_score) AS points FROM (` + strings.Join([]string{
		source("follow", each(`SELECT CAST(@v AS bigint) UNION SELECT following_id FROM user_relationships WHERE follower_id = @v`, "user_id", 20), `TRUE`, newest, 300),
		source("community", each(`SELECT community_id FROM community_members WHERE user_id = @v`, "community_id", 100), `TRUE`, newest, 200),
		source("campus", `threads`, `threads.feed_score > 0 AND threads.type <> 'REPOST'`, `threads.feed_score DESC, threads.created_at DESC`, 200),
		source("new", `threads`, `threads.type <> 'REPOST'`, newest, 100),
	}, " UNION ALL ") + `) pool LEFT JOIN threads src ON src.thread_id = pool.original_thread_id`
}()

// ForYou returns one page of the ranked feed. The first page ranks a new list and keeps it for
// the visit, so the order stays the same while the student scrolls. After the last ranked post
// the feed goes on with everything else, newest first.
//
// Cursors: "r.<visit>.<place>" inside the ranked list, "o.<visit>.<recent cursor>" after it.
func (r *threadCached) ForYou(ctx context.Context, viewerID uint, cursor string, limit int) (*threadmodel.Page, error) {
	part, visit, place := "r", "", "0"
	if cursor == "" {
		raw := make([]byte, 6)
		_, _ = rand.Read(raw)
		visit = hex.EncodeToString(raw)
	} else {
		fields := strings.Split(cursor, ".")
		if len(fields) != 3 || (fields[0] != "r" && fields[0] != "o") || len(fields[1]) != 12 {
			return nil, errInvalidCursor
		}
		part, visit, place = fields[0], fields[1], fields[2]
	}
	ids, err := r.forYouVisit(ctx, viewerID, visit)
	if err != nil {
		return nil, err
	}

	page := &threadmodel.Page{}
	if part == "r" {
		offset, err := strconv.Atoi(place)
		if err != nil || offset < 0 {
			return nil, errInvalidCursor
		}
		var next int
		if page, next, err = r.pageOfIDs(ctx, viewerID, ids, offset, limit); err != nil {
			return nil, err
		}
		if next < len(ids) {
			page.NextCursor = fmt.Sprintf("r.%s.%d", visit, next)
			return page, nil
		}
		if len(page.Threads) == limit {
			page.NextCursor = "o." + visit + "."
			return page, nil
		}
		place = ""
	}

	rest, err := r.list(ctx, viewerID, threadmodel.ListFilter{Types: []threadmodel.ThreadType{threadmodel.ThreadTypePost}}, ids, place, limit-len(page.Threads))
	if err != nil {
		return nil, err
	}
	page.Threads = append(page.Threads, rest.Threads...)
	page.Parents = append(page.Parents, rest.Parents...)
	if rest.NextCursor != "" {
		page.NextCursor = "o." + visit + "." + rest.NextCursor
	}
	return page, nil
}

// forYouVisit returns the ranked ids of a visit. When they are gone (Redis down, or a tab left
// open for long) it ranks again: the app already skips posts it has on screen.
func (r *threadCached) forYouVisit(ctx context.Context, viewerID uint, visit string) ([]uint, error) {
	key := fmt.Sprintf("feed:foryou:%d:%s", viewerID, visit)
	var ids []uint
	if err := r.cache.Get(ctx, key, &ids); err == nil {
		return ids, nil
	}
	now := time.Now()
	var pool []candidate
	if err := r.db.readDB.WithContext(ctx).Raw(forYouPoolSQL,
		sql.Named("v", viewerID), sql.Named("since", now.Add(-forYouMaxAge))).Scan(&pool).Error; err != nil {
		return nil, err
	}
	ids = rankForYou(pool, now)
	_ = r.cache.Set(ctx, key, ids, forYouVisitTTL)
	return ids, nil
}

// LastID is the newest post id. The app sends it back to ask how many posts came after it.
func (r *threadCached) LastID(ctx context.Context) (uint, error) {
	var id uint
	err := r.db.readDB.WithContext(ctx).Raw("SELECT COALESCE(MAX(thread_id), 0) FROM threads").Scan(&id).Error
	return id, err
}

// CountNew counts posts by others that came after sinceID and that the viewer may see, up to 100.
func (r *threadCached) CountNew(ctx context.Context, viewerID, sinceID uint) (int64, error) {
	key := fmt.Sprintf("feed:new:%d:%d", viewerID, sinceID)
	var count int64
	if err := r.cache.Get(ctx, key, &count); err == nil {
		return count, nil
	}
	newer := ApplyThreadVisibility(r.db.readDB.WithContext(ctx).Table("threads"), &viewerID).Select("1").
		Where("threads.thread_id > ? AND threads.type = 'POST' AND threads.user_id <> ?", sinceID, viewerID).Limit(newCountMax)
	if err := r.db.readDB.WithContext(ctx).Table("(?) AS newer", newer).Count(&count).Error; err != nil {
		return 0, err
	}
	_ = r.cache.Set(ctx, key, count, newCountTTL)
	return count, nil
}
