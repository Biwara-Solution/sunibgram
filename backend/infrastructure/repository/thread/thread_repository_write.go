package threadrepo

import (
	"context"
	"database/sql"
	"errors"

	"gorm.io/gorm"

	threadmodel "github.com/sunibgram/domain/model/thread"
	threadmediamodel "github.com/sunibgram/domain/model/thread_media"
	threadpollmodel "github.com/sunibgram/domain/model/thread_poll"
	infrarepoShared "github.com/sunibgram/infrastructure/repository/_shared"
)

func addToCount(tx *gorm.DB, threadID uint, column string, delta int) error {
	return tx.Model(&threadmodel.Thread{}).Where("thread_id = ?", threadID).
		UpdateColumn(column, gorm.Expr("GREATEST("+column+" + ?, 0)", delta)).Error
}

// Save stores the post and raises the count of the post it answers or reposts.
func (r *threadCached) Save(thread *threadmodel.Thread) error {
	return r.SaveWith(thread, nil, nil)
}

// SaveWith also stores the photos and the poll, so nobody ever sees the post without them.
func (r *threadCached) SaveWith(thread *threadmodel.Thread, media []threadmediamodel.ThreadMedia, poll *threadpollmodel.ThreadPoll) error {
	if err := r.validateThreadEventExists(thread.EventID); err != nil {
		return err
	}
	isRepost := thread.Type == threadmodel.ThreadTypeRepost && thread.OriginalThreadID != nil
	if err := r.db.writeDB.Transaction(func(tx *gorm.DB) error {
		if err := tx.Create(thread).Error; err != nil {
			return err
		}
		if thread.EventID != nil {
			if err := syncThreadEvent(tx, thread.ThreadID, thread.EventID); err != nil {
				return err
			}
		}
		if len(media) > 0 {
			for i := range media {
				media[i].ThreadID = thread.ThreadID
			}
			if err := tx.Create(&media).Error; err != nil {
				return err
			}
		}
		if poll != nil {
			poll.ThreadID = thread.ThreadID
			if err := tx.Omit("Options").Create(poll).Error; err != nil {
				return err
			}
			for i := range poll.Options {
				poll.Options[i].PollID = poll.PollID
			}
			if err := tx.Create(&poll.Options).Error; err != nil {
				return err
			}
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
	if err := r.db.writeDB.Transaction(func(tx *gorm.DB) error {
		if err := tx.Model(&threadmodel.Thread{}).Where("thread_id = ?", thread.ThreadID).
			UpdateColumns(map[string]any{
				"content":    thread.Content,
				"updated_at": gorm.Expr("NOW()"),
			}).Error; err != nil || !thread.EventIDUpdated {
			return err
		}
		return syncThreadEvent(tx, thread.ThreadID, thread.EventID)
	}); err != nil {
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

func syncThreadEvent(tx *gorm.DB, threadID uint, eventID *string) error {
	if err := tx.Where("thread_id = ?", threadID).Delete(&threadmodel.ThreadEvent{}).Error; err != nil {
		return err
	}
	if eventID == nil || *eventID == "" {
		return nil
	}
	return tx.Create(&threadmodel.ThreadEvent{ThreadID: threadID, EventID: *eventID}).Error
}

func (r *threadCached) IncrementShareCount(threadID uint) error {
	return r.countOne(threadID, "share_count")
}

func (r *threadCached) CountMessageReply(threadID uint) error {
	return r.countOne(threadID, "comment_count")
}

func (r *threadCached) countOne(threadID uint, column string) error {
	if err := addToCount(r.db.writeDB, threadID, column, 1); err != nil {
		return err
	}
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
				UNION ALL SELECT t.thread_id FROM threads t JOIN talk ON t.original_thread_id = talk.thread_id AND t.type = 'REPOST'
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
	if err := r.db.readDB.Select("thread_id, user_id, parent_id, type, original_thread_id").
		First(&thread, id).Error; err != nil {
		return err
	}
	isRepost := thread.Type == threadmodel.ThreadTypeRepost && thread.OriginalThreadID != nil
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
	r.forget(id)
	r.forgetPointedAt(&thread)
	return nil
}
