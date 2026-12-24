package threadrepo

import (
	"context"

	"gorm.io/gorm"

	threadmodel "github.com/sunibgram/domain/model/thread"
)

// FindByID returns the post with the post it reposts, without asking who may see it.
func (r *threadCached) FindByID(id uint) (*threadmodel.Thread, error) {
	threads, err := r.FindByIDs([]uint{id})
	if err != nil {
		return nil, err
	}
	if len(threads) == 0 {
		return nil, gorm.ErrRecordNotFound
	}
	return &threads[0], nil
}

// FindByIDs keeps the order of ids and leaves out posts that are gone.
func (r *threadCached) FindByIDs(ids []uint) ([]threadmodel.Thread, error) {
	ctx := context.Background()
	posts, err := r.loadPosts(ctx, ids)
	if err != nil {
		return nil, err
	}
	originalIDs := make([]uint, 0)
	for _, post := range posts {
		if post.OriginalThreadID != nil {
			originalIDs = append(originalIDs, *post.OriginalThreadID)
		}
	}
	originals, err := r.loadPosts(ctx, originalIDs)
	if err != nil {
		return nil, err
	}
	threads := make([]threadmodel.Thread, 0, len(ids))
	for _, id := range ids {
		if post, ok := posts[id]; ok {
			thread := *post
			if thread.OriginalThreadID != nil {
				thread.OriginalThread = originals[*thread.OriginalThreadID]
			}
			threads = append(threads, thread)
		}
	}
	return threads, nil
}

// FindAround returns what surrounds an open post, in reading order: the posts it answers, the
// post, and the posts its author added below it. Replies by others come from List.
func (r *threadCached) FindAround(ctx context.Context, viewerID, threadID uint) (*threadmodel.Page, error) {
	var ids []uint
	if err := r.db.readDB.WithContext(ctx).Raw(`
		WITH RECURSIVE above AS (
			SELECT thread_id, parent_id, 0 AS depth FROM threads WHERE thread_id = @id
			UNION ALL
			SELECT t.thread_id, t.parent_id, above.depth + 1
			FROM threads t JOIN above ON t.thread_id = above.parent_id WHERE above.depth < 100
		), below AS (
			SELECT thread_id, user_id, 0 AS depth, created_at FROM threads WHERE thread_id = @id
			UNION ALL
			SELECT t.thread_id, t.user_id, below.depth + 1, t.created_at
			FROM threads t JOIN below ON t.parent_id = below.thread_id AND t.user_id = below.user_id WHERE below.depth < 100
		)
		SELECT thread_id FROM (
			SELECT thread_id, -depth AS place, NULL::timestamptz AS created_at FROM above
			UNION ALL
			(SELECT thread_id, depth, created_at FROM below WHERE depth > 0 ORDER BY depth, created_at LIMIT 100)
		) around ORDER BY place, created_at`, map[string]any{"id": threadID}).Scan(&ids).Error; err != nil {
		return nil, err
	}
	// A reply stays readable when the post it answers is gone, so only the post itself is checked.
	byID, err := rowsByID(ApplyThreadVisibility(r.db.readDB.WithContext(ctx).Table("threads"), &viewerID), ids)
	if err != nil {
		return nil, err
	}
	rows := make([]listRow, 0, len(ids))
	for _, id := range ids {
		if row, ok := byID[id]; ok {
			if row.ParentID != nil {
				if _, visible := byID[*row.ParentID]; !visible {
					row.ParentID = nil
				}
			}
			rows = append(rows, row)
		}
	}
	return r.pageOfRows(ctx, rows)
}
