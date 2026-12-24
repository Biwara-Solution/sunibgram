package threadrepo

import (
	"context"
	"database/sql"
	"errors"

	"gorm.io/gorm"

	threadmodel "github.com/sunibgram/domain/model/thread"
	infrarepoShared "github.com/sunibgram/infrastructure/repository/_shared"
)

func addToCount(tx *gorm.DB, threadID uint, column string, delta int) error {
	return tx.Model(&threadmodel.Thread{}).Where("thread_id = ?", threadID).
		UpdateColumn(column, gorm.Expr("GREATEST("+column+" + ?, 0)", delta)).Error
}

// Save stores the post and raises the count of the post it answers or reposts.
func (r *threadCached) Save(thread *threadmodel.Thread) error {
	if err := r.validateThreadEventExists(thread.EventID); err != nil {
		return err
	}
	isRepost := thread.Type == threadmodel.ThreadTypeRepost && thread.OriginalThreadID != nil
	if err := r.db.writeDB.Transaction(func(tx *gorm.DB) error {
		if err := tx.Create(thread).Error; err != nil {
			return err
		}
		if isRepost {
			return addToCount(tx, *thread.OriginalThreadID, "repost_count", 1)
		}
		if thread.ParentID != nil {
			return addToCount(tx, *thread.ParentID, "comment_count", 1)
		}
		return nil
	}); err != nil {
		return err
	}
	if err := r.syncThreadEvent(thread.ThreadID, thread.EventID, thread.IsOfficial, thread.EventID != nil); err != nil {
		return err
	}
	if isRepost {
		infrarepoShared.PatchEventCounterByThreadID(r.db.writeDB, r.cache, *thread.OriginalThreadID, "repost_count", 1)
	}
	r.forgetPointedAt(thread)
	return nil
}

func (r *threadCached) forget(threadIDs ...uint) {
	infrarepoShared.ForgetPosts(context.Background(), r.cache, threadIDs...)
}

// forgetPointedAt drops the cached post that this one answers or reposts, because its count changed.
func (r *threadCached) forgetPointedAt(thread *threadmodel.Thread) {
	if thread.OriginalThreadID != nil {
		r.forget(*thread.OriginalThreadID)
	}
	if thread.ParentID != nil {
		r.forget(*thread.ParentID)
	}
}

func (r *threadCached) Update(thread *threadmodel.Thread) error {
	if thread.EventIDUpdated {
		if err := r.validateThreadEventExists(thread.EventID); err != nil {
			return err
		}
	}
	if err := r.db.writeDB.Model(&threadmodel.Thread{}).Where("thread_id = ?", thread.ThreadID).
		UpdateColumns(map[string]any{
			"content":    thread.Content,
			"updated_at": gorm.Expr("NOW()"),
		}).Error; err != nil {
		return err
	}
	if err := r.syncThreadEvent(thread.ThreadID, thread.EventID, thread.IsOfficial, thread.EventIDUpdated); err != nil {
		return err
	}
	r.forget(thread.ThreadID)
	return nil
}

func (r *threadCached) UpdateReplyPermission(threadID uint, replyPermission threadmodel.ReplyPermission) error {
	if err := r.db.writeDB.Model(&threadmodel.Thread{}).
		Where("thread_id = ?", threadID).
		UpdateColumns(map[string]any{
			"reply_permission": replyPermission,
			"updated_at":       gorm.Expr("NOW()"),
		}).Error; err != nil {
		return err
	}
	r.forget(threadID)
	return nil
}

func (r *threadCached) validateThreadEventExists(eventID *string) error {
	if eventID == nil || *eventID == "" {
		return nil
	}
	var exists bool
	if err := r.db.readDB.Model(&threadmodel.Event{}).Select("1").Where("id = ?", *eventID).Limit(1).Scan(&exists).Error; err != nil {
		return err
	}
	if !exists {
		return errors.New("event not found")
	}
	return nil
}

func (r *threadCached) syncThreadEvent(threadID uint, eventID *string, isOfficial, replace bool) error {
	if !replace {
		return nil
	}
	oldEventID, hadOldEvent := infrarepoShared.EventIDForThread(r.db.readDB, threadID)
	var stats threadmodel.Thread
	_ = r.db.readDB.Select("like_count", "repost_count", "share_count").First(&stats, threadID).Error
	if err := r.db.writeDB.Where("thread_id = ?", threadID).Delete(&threadmodel.ThreadEvent{}).Error; err != nil {
		return err
	}
	if eventID == nil || *eventID == "" {
		if hadOldEvent {
			infrarepoShared.PatchEventCounters(r.db.writeDB, r.cache, oldEventID, -1, -stats.LikeCount, -stats.RepostCount, -stats.ShareCount)
			infrarepoShared.RefreshEventParticipantCount(r.db.writeDB, r.cache, oldEventID)
		}
		return nil
	}
	if err := r.db.writeDB.Create(&threadmodel.ThreadEvent{ThreadID: threadID, EventID: *eventID, IsOfficial: isOfficial}).Error; err != nil {
		return err
	}
	if !hadOldEvent || oldEventID != *eventID {
		if hadOldEvent {
			infrarepoShared.PatchEventCounters(r.db.writeDB, r.cache, oldEventID, -1, -stats.LikeCount, -stats.RepostCount, -stats.ShareCount)
			infrarepoShared.RefreshEventParticipantCount(r.db.writeDB, r.cache, oldEventID)
		}
		infrarepoShared.PatchEventCounters(r.db.writeDB, r.cache, *eventID, 1, stats.LikeCount, stats.RepostCount, stats.ShareCount)
		infrarepoShared.RefreshEventParticipantCount(r.db.writeDB, r.cache, *eventID)
	}
	return nil
}

func (r *threadCached) IncrementShareCount(threadID uint) error {
	if err := addToCount(r.db.writeDB, threadID, "share_count", 1); err != nil {
		return err
	}
	infrarepoShared.PatchEventCounterByThreadID(r.db.writeDB, r.cache, threadID, "share_count", 1)
	r.forget(threadID)
	return nil
}

// Delete removes the post, its reposts and, through the table links, its likes, saves, media and
// poll. Replies stay.
func (r *threadCached) LeaveCommunity(id uint) error {
	var ids []uint
	if err := r.db.writeDB.Transaction(func(tx *gorm.DB) error {
		if err := tx.Raw(`WITH talk AS (SELECT thread_id FROM threads WHERE thread_id = @id OR root_id = @id)
			UPDATE threads SET community_id = NULL WHERE thread_id IN (
				SELECT thread_id FROM talk
				UNION ALL SELECT t.thread_id FROM threads t JOIN talk ON t.original_thread_id = talk.thread_id
			) RETURNING thread_id`, sql.Named("id", id)).Scan(&ids).Error; err != nil {
			return err
		}
		return tx.Exec("DELETE FROM community_thread_pins WHERE thread_id = ?", id).Error
	}); err != nil {
		return err
	}
	infrarepoShared.ForgetPosts(context.Background(), r.cache, ids...)
	return nil
}

func (r *threadCached) Delete(id uint) error {
	var thread threadmodel.Thread
	if err := r.db.readDB.Select("thread_id, user_id, parent_id, type, original_thread_id, like_count, repost_count").
		First(&thread, id).Error; err != nil {
		return err
	}
	isRepost := thread.Type == threadmodel.ThreadTypeRepost && thread.OriginalThreadID != nil
	eventID, hasEvent := infrarepoShared.EventIDForThread(r.db.readDB, id)
	if err := r.db.writeDB.Transaction(func(tx *gorm.DB) error {
		gone := tx.Delete(&threadmodel.Thread{}, id)
		if gone.Error != nil || gone.RowsAffected == 0 {
			return gone.Error
		}
		if isRepost {
			return addToCount(tx, *thread.OriginalThreadID, "repost_count", -1)
		}
		if thread.ParentID != nil {
			if err := addToCount(tx, *thread.ParentID, "comment_count", -1); err != nil {
				return err
			}
		}
		return tx.Where("type = ? AND original_thread_id = ?", threadmodel.ThreadTypeRepost, id).Delete(&threadmodel.Thread{}).Error
	}); err != nil {
		return err
	}
	if isRepost {
		infrarepoShared.PatchEventCounterByThreadID(r.db.writeDB, r.cache, *thread.OriginalThreadID, "repost_count", -1)
	}
	if hasEvent {
		infrarepoShared.PatchEventCounter(r.db.writeDB, r.cache, eventID, "thread_count", -1)
		infrarepoShared.PatchEventCounter(r.db.writeDB, r.cache, eventID, "like_count", -thread.LikeCount)
		infrarepoShared.PatchEventCounter(r.db.writeDB, r.cache, eventID, "repost_count", -thread.RepostCount)
		infrarepoShared.RefreshEventParticipantCount(r.db.writeDB, r.cache, eventID)
	}
	r.forget(id)
	r.forgetPointedAt(&thread)
	return nil
}
