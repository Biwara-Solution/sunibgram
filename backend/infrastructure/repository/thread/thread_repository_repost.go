package threadrepo

import (
	"context"
	"database/sql"

	threadmodel "github.com/sunibgram/domain/model/thread"
)

func (r *threadCached) ExistsRepost(userID, originalThreadID uint) (bool, error) {
	var exists bool
	err := r.db.readDB.Model(&threadmodel.Thread{}).Select("1").
		Where("user_id = ? AND type = ? AND original_thread_id = ?", userID, threadmodel.ThreadTypeRepost, originalThreadID).
		Limit(1).Scan(&exists).Error
	return exists, err
}

func (r *threadCached) DeleteRepost(userID, originalThreadID uint) error {
	var repost threadmodel.Thread
	if err := r.db.readDB.Select("thread_id").
		Where("user_id = ? AND type = ? AND original_thread_id = ?", userID, threadmodel.ThreadTypeRepost, originalThreadID).
		First(&repost).Error; err != nil {
		return err
	}
	return r.Delete(repost.ThreadID)
}

// ViewerFlags reads the flags of one page straight from the tables. Every part is a lookup by
// key, so it is cheaper to ask than to keep a copy of everything a student ever liked.
func (r *threadCached) ViewerFlags(ctx context.Context, viewerID uint, threadIDs []uint) (map[uint]threadmodel.ViewerFlags, error) {
	flags := make(map[uint]threadmodel.ViewerFlags, len(threadIDs))
	if viewerID == 0 || len(threadIDs) == 0 {
		return flags, nil
	}
	var rows []struct {
		Flag     string
		ThreadID uint
	}
	if err := r.db.readDB.WithContext(ctx).Raw(`
		SELECT 'liked' AS flag, thread_id FROM likes WHERE user_id = @v AND thread_id IN @ids
		UNION ALL SELECT 'saved', thread_id FROM bookmarks WHERE user_id = @v AND thread_id IN @ids
		UNION ALL SELECT 'reposted', original_thread_id FROM threads WHERE user_id = @v AND type = 'REPOST' AND original_thread_id IN @ids
		UNION ALL SELECT 'pinned', thread_id FROM thread_pins WHERE user_id = @v AND thread_id IN @ids
		UNION ALL SELECT 'following', t.thread_id FROM threads t
			JOIN user_relationships f ON f.follower_id = @v AND f.following_id = t.user_id
			WHERE t.thread_id IN @ids
		UNION ALL SELECT 'closed', t.thread_id FROM threads t
			JOIN threads root ON root.thread_id = COALESCE(t.root_id, t.thread_id)
			WHERE t.thread_id IN @ids AND root.reply_permission <> 'EVERYONE' AND root.user_id <> @v AND NOT (
				EXISTS (SELECT 1 FROM user_relationships f WHERE f.follower_id = root.user_id AND f.following_id = @v)
				AND (root.reply_permission = 'FOLLOWING' OR
					EXISTS (SELECT 1 FROM user_relationships f WHERE f.follower_id = @v AND f.following_id = root.user_id)))`,
		sql.Named("v", viewerID), sql.Named("ids", threadIDs)).Scan(&rows).Error; err != nil {
		return nil, err
	}
	for _, row := range rows {
		f := flags[row.ThreadID]
		switch row.Flag {
		case "liked":
			f.Liked = true
		case "saved":
			f.Saved = true
		case "reposted":
			f.Reposted = true
		case "pinned":
			f.Pinned = true
		case "following":
			f.Following = true
		case "closed":
			f.CannotReply = true
		}
		flags[row.ThreadID] = f
	}
	return flags, nil
}
