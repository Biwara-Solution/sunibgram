package threadrepo

import (
	"context"
	"database/sql"
	"encoding/json"
	"fmt"
	"regexp"
	"strconv"
	"strings"
	"time"

	"gorm.io/gorm"

	threadmodel "github.com/sunibgram/domain/model/thread"
	infrarepoShared "github.com/sunibgram/infrastructure/repository/_shared"
)

const (
	topListTTL = time.Minute
	topListMax = 500
	// A shorter list is ranked each time: in a new community the first post must show at once.
	topListCacheFrom = 20
	// shortcut: Top ranks the newest 1,000 matches. Raise it, or store a score per post, when
	// people miss older popular posts.
	topListPool = 1000
	// Above this many followed people, walking through the newest posts finds enough of them sooner.
	listOwnersMax = 500

	likesSQL      = "threads.like_count"
	engagementSQL = "(threads.like_count + 3 * threads.comment_count + 5 * threads.repost_count + 4 * threads.bookmark_count + 2 * threads.share_count)"
)

var errInvalidCursor = infrarepoShared.ErrInvalidCursor

// parentVisibleSQL drops a reply when the viewer may not see the post it answers. People still
// find their own reply when that post was deleted. Others do not: it could have been private.
var parentVisibleSQL = `(threads.parent_id IS NULL OR EXISTS (
	SELECT 1 FROM threads parent WHERE parent.thread_id = threads.parent_id
	AND ` + strings.ReplaceAll(postVisibleSQL, "T.", "parent.") + `)
	OR threads.user_id = @v AND NOT EXISTS (SELECT 1 FROM threads parent WHERE parent.thread_id = threads.parent_id))`

type listRow struct {
	ThreadID         uint
	ParentID         *uint
	OriginalThreadID *uint
	At               time.Time
	Size             int // of the pool this row was picked from
}

// List returns one page of posts the viewer may see. Recent lists continue after the last post
// of the previous page, so new posts never shift or repeat rows. Top lists walk through a ranked
// list that is shared by all viewers for a minute.
func (r *threadCached) List(ctx context.Context, viewerID uint, f threadmodel.ListFilter, cursor string, limit int) (*threadmodel.Page, error) {
	f.Query = strings.TrimSpace(f.Query)
	if f.Sort != threadmodel.ListRecent {
		ids, err := r.topIDs(ctx, viewerID, f)
		if err != nil {
			return nil, err
		}
		offset := 0
		if cursor != "" {
			if offset, err = strconv.Atoi(cursor); err != nil || offset < 0 {
				return nil, errInvalidCursor
			}
		}
		page, next, err := r.pageOfIDs(ctx, viewerID, ids, offset, limit)
		if err != nil {
			return nil, err
		}
		if next < len(ids) {
			page.NextCursor = strconv.Itoa(next)
		}
		return page, nil
	}

	return r.list(ctx, viewerID, f, nil, cursor, limit)
}

// list reads a recent list, without the posts in skip.
func (r *threadCached) list(ctx context.Context, viewerID uint, f threadmodel.ListFilter, skip []uint, cursor string, limit int) (*threadmodel.Page, error) {
	// Following and My communities read the newest posts of each owner through the index. Walking
	// through everyone's posts to find them takes five times longer, unless there are many owners.
	owners, member, owner := "", "", ""
	if f.Following {
		owners, member, owner = "SELECT following_id FROM user_relationships WHERE follower_id = ?", "following_id", "user_id"
	} else if f.MyCommunities {
		owners, member, owner = "SELECT community_id FROM community_members WHERE user_id = ?", "community_members.community_id", "community_id"
	}
	many := false
	if owners != "" {
		if err := r.db.readDB.WithContext(ctx).Raw("SELECT EXISTS ("+owners+" OFFSET ?)", viewerID, listOwnersMax).Scan(&many).Error; err != nil {
			return nil, err
		}
		f.Following, f.MyCommunities = false, false
	}
	q, at, err := r.listQuery(ctx, viewerID, f)
	if err != nil {
		return nil, err
	}
	if many {
		// OFFSET 0 keeps the check per post, so the newest posts are read first.
		q = q.Where("EXISTS ("+owners+" AND "+member+" = threads."+owner+" OFFSET 0)", viewerID)
	} else if owners != "" {
		q = q.Where("threads." + owner + " = owner.id")
	}
	if len(skip) > 0 {
		q = q.Where("threads.thread_id NOT IN ?", skip)
	}
	if cursor != "" {
		after, id, err := infrarepoShared.DecodeCursor(cursor)
		if err != nil {
			return nil, err
		}
		q = q.Where("("+at+".created_at, "+at+".thread_id) < (?, ?)", after, id)
	}
	var rows []listRow
	newest := func(q *gorm.DB, n int) *gorm.DB {
		return q.Select("threads.thread_id, threads.parent_id, threads.original_thread_id, " + at + ".created_at AS at").
			Order(at + ".created_at DESC, " + at + ".thread_id DESC").Limit(n)
	}
	ofOwners := func(q *gorm.DB, n int) *gorm.DB {
		return r.db.readDB.WithContext(ctx).Table("("+owners+") AS owner (id) CROSS JOIN LATERAL (?) AS post", viewerID, newest(q, n)).
			Select("post.*").Order("at DESC, thread_id DESC").Limit(n)
	}
	each, pool := owners != "" && !many, 2*(limit+1)
	if each {
		// Who may see a post is the expensive part, so it is asked for the newest posts of all owners
		// together and not for a page of each. That is exact unless too many of them are hidden.
		found := r.db.readDB.WithContext(ctx).Table("(SELECT *, count(*) OVER () AS size FROM (?) AS newest) AS pool", ofOwners(q.Session(&gorm.Session{}), pool)).
			Joins("JOIN threads ON threads.thread_id = pool.thread_id")
		if err := onlyVisible(found, viewerID).Select("pool.*").Order("pool.at DESC, pool.thread_id DESC").Limit(limit + 1).Scan(&rows).Error; err != nil {
			return nil, err
		}
	}
	if !each || len(rows) == 0 || len(rows) <= limit && rows[0].Size == pool {
		if !f.Archived {
			q = onlyVisible(q, viewerID)
		}
		if each {
			q = ofOwners(q, limit+1)
		} else {
			q = newest(q, limit+1)
		}
		rows = nil
		if err := q.Scan(&rows).Error; err != nil {
			return nil, err
		}
	}
	next := ""
	if len(rows) > limit {
		rows = rows[:limit]
		next = infrarepoShared.EncodeCursor(rows[limit-1].At, rows[limit-1].ThreadID)
	}
	page, err := r.pageOfRows(ctx, rows)
	if err != nil {
		return nil, err
	}
	page.NextCursor = next
	if f.LikedByViewer || f.SavedByViewer || f.CollectionID != 0 {
		page.ActionAt = make([]time.Time, 0, len(page.Threads))
		times := make(map[uint]time.Time, len(rows))
		for _, row := range rows {
			times[row.ThreadID] = row.At
		}
		for _, t := range page.Threads {
			page.ActionAt = append(page.ActionAt, times[t.ThreadID])
		}
	}
	return page, nil
}

func onlyVisible(q *gorm.DB, viewerID uint) *gorm.DB {
	return ApplyThreadVisibility(q, &viewerID).Where(parentVisibleSQL, map[string]any{"v": viewerID})
}

// listQuery applies the filter. The second result is the table whose created_at orders the list.
func (r *threadCached) listQuery(ctx context.Context, viewerID uint, f threadmodel.ListFilter) (*gorm.DB, string, error) {
	db := r.db.readDB.WithContext(ctx)
	q, at := db.Table("threads"), "threads"
	switch {
	case f.CollectionID != 0:
		q, at = q.Joins("JOIN bookmark_collection_items item ON item.thread_id = threads.thread_id").Where("item.collection_id = ?", f.CollectionID), "item"
	case f.LikedByViewer:
		q, at = q.Joins("JOIN likes ON likes.thread_id = threads.thread_id").Where("likes.user_id = ?", viewerID), "likes"
	case f.SavedByViewer:
		q, at = q.Joins("JOIN bookmarks ON bookmarks.thread_id = threads.thread_id").Where("bookmarks.user_id = ?", viewerID), "bookmarks"
	}
	if f.AuthorID != 0 {
		q = q.Where("threads.user_id = ?", f.AuthorID)
	}
	if f.Archived {
		q = q.Where("threads.user_id = ? AND threads.type = 'POST' AND threads.archived_at <= now()", viewerID)
	}
	if f.Author != "" {
		q = q.Where("threads.user_id IN (SELECT user_id FROM users WHERE user_name ILIKE ?)", infrarepoShared.EscapeLike(f.Author))
	}
	if f.Days > 0 {
		q = q.Where("threads.created_at > now() - make_interval(days => ?)", f.Days)
	}
	if f.NotAuthorID != 0 {
		q = q.Where("threads.user_id <> ?", f.NotAuthorID)
	}
	if f.ParentID != 0 {
		q = q.Where("threads.parent_id = ?", f.ParentID)
	}
	if f.QuoteOf != 0 {
		q = q.Where("threads.original_thread_id = ? AND threads.type <> 'REPOST'", f.QuoteOf)
	}
	if f.CommunityID != 0 {
		q = q.Where("threads.community_id = ?", f.CommunityID)
	}
	if f.FacultyID != 0 {
		q = q.Where("threads.user_id IN (SELECT user_id FROM user_faculties WHERE faculty_id = ?)", f.FacultyID)
	}
	if f.Following {
		q = q.Where("threads.user_id IN (SELECT following_id FROM user_relationships WHERE follower_id = ?)", viewerID)
	}
	if f.MyCommunities {
		q = q.Where("threads.community_id IN (SELECT community_id FROM community_members WHERE user_id = ?)", viewerID)
	}
	if f.EventID != "" {
		// Posts of the event, plus replies to them and reposts of them.
		tagged := db.Table("thread_events").Select("thread_id").Where("event_id = ?", f.EventID)
		q = q.Where(`threads.thread_id IN (WITH tagged AS (?)
			SELECT thread_id FROM tagged
			UNION SELECT t.thread_id FROM threads t JOIN tagged ON t.root_id = tagged.thread_id
			UNION SELECT t.thread_id FROM threads t JOIN tagged ON t.original_thread_id = tagged.thread_id AND t.type = 'REPOST')`, tagged)
	}
	if f.HasMedia {
		q = q.Where("EXISTS (SELECT 1 FROM thread_media m WHERE m.thread_id = threads.thread_id)")
	}
	if f.Wanted {
		q = q.Where(wantedSQL, sql.Named("v", viewerID))
	}
	if f.SeenOften {
		q = q.Where(notHiddenSQL, sql.Named("v", viewerID)).
			Where("threads.thread_id IN (SELECT thread_id FROM post_seen WHERE user_id = ? AND times >= ?)", viewerID, forYouMaxSeen)
	}
	if len(f.Types) > 0 {
		q = q.Where("threads.type IN ?", f.Types)
	}
	if len(f.AnyTopic) > 0 || len(f.OrBy) > 0 {
		match := db.Where("threads.user_id IN ?", append([]uint{0}, f.OrBy...))
		if len(f.AnyTopic) > 0 {
			match = match.Or("threads.type <> 'REPOST' AND threads.content ~* ?", wordPattern(f.AnyTopic))
		}
		q = q.Where(match)
	}
	if f.Query != "" {
		q = q.Where("threads.type <> 'REPOST'")
		q = q.Where("threads.content ILIKE ?", infrarepoShared.LikePattern(f.Query))
	}
	return q, at, nil
}

// aroundWord is a space or an ASCII sign. The text index works only with a short list like this one:
// with "anything but a letter" a rare word reads every post. So a word beside an emoji is not found.
const aroundWord = "[ \\n\\t\\r#(.,?!:;)\"'/@*+=~&%$<>{}|`^\\\\\\-\\[\\]]"

// wordPattern matches whole words, so the topic "lab" does not find "label".
func wordPattern(words []string) string {
	quoted := make([]string, len(words))
	for i, word := range words {
		quoted[i] = regexp.QuoteMeta(word)
	}
	return "(^|" + aroundWord + ")(" + strings.Join(quoted, "|") + ")($|" + aroundWord + ")"
}

// topIDs ranks the newest matches by reactions. Reposts are left out: the original already
// carries their count.
func (r *threadCached) topIDs(ctx context.Context, viewerID uint, f threadmodel.ListFilter) ([]uint, error) {
	raw, err := json.Marshal(f)
	if err != nil {
		return nil, err
	}
	key := "thread:top:" + string(raw)
	if f.Following || f.MyCommunities || f.LikedByViewer || f.SavedByViewer {
		key += fmt.Sprintf(":viewer:%d", viewerID)
	}
	var ids []uint
	// Replies are few and people look for their own right after sending it, so they are not cached.
	cached := f.ParentID == 0
	if cached {
		if err := r.cache.Get(ctx, key, &ids); err == nil {
			return ids, nil
		}
	}
	v, err, _ := r.build.Do(key, func() (any, error) {
		// Shared by every request that waits, so it must not stop when the first one leaves.
		ctx := context.WithoutCancel(ctx)
		q, _, err := r.listQuery(ctx, viewerID, f)
		if err != nil {
			return nil, err
		}
		score := engagementSQL
		if f.Sort == threadmodel.ListLikes {
			score = likesSQL
		}
		newest := q.Where("threads.type <> 'REPOST'").
			Select("threads.thread_id, threads.created_at, " + score + " AS score").
			Order("threads.created_at DESC, threads.thread_id DESC").Limit(topListPool)
		ids := []uint{}
		if err := r.db.readDB.WithContext(ctx).Table("(?) AS newest", newest).
			Order("score DESC, created_at DESC, thread_id DESC").Limit(topListMax).
			Pluck("thread_id", &ids).Error; err != nil {
			return nil, err
		}
		if cached && len(ids) >= topListCacheFrom {
			_ = r.cache.Set(ctx, key, ids, topListTTL)
		}
		return ids, nil
	})
	if err != nil {
		return nil, err
	}
	return v.([]uint), nil
}

// pageOfIDs reads a page from an ordered list of ids, skipping posts the viewer may not see or
// that are gone. It returns the place in the list where the next page starts.
func (r *threadCached) pageOfIDs(ctx context.Context, viewerID uint, ids []uint, offset, limit int) (*threadmodel.Page, int, error) {
	picked := make([]listRow, 0, limit)
	for offset < len(ids) && len(picked) < limit {
		chunk := ids[offset:min(offset+limit, len(ids))]
		byID, err := rowsByID(onlyVisible(r.db.readDB.WithContext(ctx).Table("threads"), viewerID), chunk)
		if err != nil {
			return nil, 0, err
		}
		for _, id := range chunk {
			if len(picked) == limit {
				break
			}
			offset++
			if row, ok := byID[id]; ok {
				picked = append(picked, row)
			}
		}
	}
	page, err := r.pageOfRows(ctx, picked)
	return page, offset, err
}

func rowsByID(q *gorm.DB, ids []uint) (map[uint]listRow, error) {
	var rows []listRow
	if err := q.Select("threads.thread_id, threads.parent_id, threads.original_thread_id").
		Where("threads.thread_id IN ?", ids).Scan(&rows).Error; err != nil {
		return nil, err
	}
	byID := make(map[uint]listRow, len(rows))
	for _, row := range rows {
		byID[row.ThreadID] = row
	}
	return byID, nil
}

// pageOfRows loads the posts, the posts they answer and the posts they repost in one step.
func (r *threadCached) pageOfRows(ctx context.Context, rows []listRow) (*threadmodel.Page, error) {
	page := &threadmodel.Page{Threads: make([]threadmodel.Thread, 0, len(rows)), Parents: make([]*threadmodel.Thread, 0, len(rows))}
	ids := make([]uint, 0, 2*len(rows))
	for _, row := range rows {
		ids = append(ids, row.ThreadID)
		if row.ParentID != nil {
			ids = append(ids, *row.ParentID)
		}
		if row.OriginalThreadID != nil {
			ids = append(ids, *row.OriginalThreadID)
		}
	}
	posts, err := r.loadPosts(ctx, ids)
	if err != nil {
		return nil, err
	}
	for _, row := range rows {
		post, ok := posts[row.ThreadID]
		if !ok {
			continue
		}
		thread := *post
		if row.OriginalThreadID != nil {
			thread.OriginalThread = posts[*row.OriginalThreadID]
		}
		if thread.Type == threadmodel.ThreadTypeRepost && thread.OriginalThread == nil {
			continue
		}
		var parent *threadmodel.Thread
		if row.ParentID != nil {
			parent = posts[*row.ParentID]
		}
		page.Threads = append(page.Threads, thread)
		page.Parents = append(page.Parents, parent)
	}
	return page, nil
}

// loadPosts reads posts from the cache and fills the gaps from the database. A cached post never
// holds the post it reposts: that one has its own entry, so its counts stay right.
func (r *threadCached) loadPosts(ctx context.Context, ids []uint) (map[uint]*threadmodel.Thread, error) {
	posts := make(map[uint]*threadmodel.Thread, len(ids))
	keys := make([]string, 0, len(ids))
	for _, id := range ids {
		if _, seen := posts[id]; id != 0 && !seen {
			posts[id] = nil
			keys = append(keys, ThreadKey(id))
		}
	}
	if len(keys) == 0 {
		return posts, nil
	}
	hits, _ := r.cache.MGet(ctx, keys)
	missing := make([]uint, 0)
	for id := range posts {
		var t threadmodel.Thread
		if raw, ok := hits[ThreadKey(id)]; ok && json.Unmarshal(raw, &t) == nil {
			posts[id] = &t
		} else {
			missing = append(missing, id)
			delete(posts, id)
		}
	}
	if len(missing) == 0 {
		return posts, nil
	}
	var rows []threadmodel.Thread
	if err := preloadPost(r.db.readDB.WithContext(ctx)).Where("threads.thread_id IN ?", missing).Find(&rows).Error; err != nil {
		return nil, err
	}
	entries := make(map[string]any, len(rows))
	for i := range rows {
		posts[rows[i].ThreadID] = &rows[i]
		entries[ThreadKey(rows[i].ThreadID)] = rows[i]
	}
	_ = r.cache.MSet(ctx, entries, r.ttl)
	return posts, nil
}
