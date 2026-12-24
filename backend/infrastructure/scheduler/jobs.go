package scheduler

import (
	"context"
	"fmt"
	"time"

	"golang.org/x/sync/errgroup"
	"gorm.io/gorm"

	notificationmodel "github.com/sunibgram/domain/model/notification"
	sessionrepoiface "github.com/sunibgram/domain/repository/session"
	threadrepoiface "github.com/sunibgram/domain/repository/thread"
	authsvciface "github.com/sunibgram/domain/service/auth"
	emailsvciface "github.com/sunibgram/domain/service/email"
	notificationsvciface "github.com/sunibgram/domain/service/notification"
	verificationsvciface "github.com/sunibgram/domain/service/verification"
)

func FeedScores(db *gorm.DB) Job {
	// The raw score, without age: the ranking in for_you_rank.go applies the age when it reads.
	// Rows that did not change are skipped. A post that someone likes or views right now waits for the
	// next minute: waiting for it here could make both block each other.
	const score = `(like_count + 3 * comment_count + 5 * repost_count + 4 * bookmark_count + 2 * share_count)::float`
	return Job{Name: "feed scores", Period: Every(time.Minute), Run: func(ctx context.Context) error {
		return db.WithContext(ctx).Exec(`UPDATE threads SET feed_score = ` + score + `
			WHERE thread_id IN (SELECT thread_id FROM threads
				WHERE created_at > now() - interval '7 days' AND feed_score IS DISTINCT FROM ` + score + `
				ORDER BY thread_id FOR NO KEY UPDATE SKIP LOCKED)`).Error
	}}
}

// Views adds up who saw what since the last minute.
func Views(threads threadrepoiface.IThreadRepository) Job {
	return Job{Name: "count views", Period: Every(time.Minute), Run: threads.CountViews}
}

// ArchiveOldPosts archives posts by the age their authors chose in Settings.
func ArchiveOldPosts(threads threadrepoiface.IThreadRepository) Job {
	return Job{Name: "archive old posts", Period: Every(time.Hour), Run: func(ctx context.Context) error {
		return threads.ArchiveOld(ctx, 0)
	}}
}

func EventReminders(svc notificationsvciface.INotificationService) Job {
	return Job{Name: "event reminders", Period: Every(10 * time.Minute), Run: svc.SendEventReminders}
}

// SeenPosts deletes who saw what 30 days after the last time, as the Privacy page promises.
func SeenPosts(db *gorm.DB) Job {
	return Job{Name: "delete old seen posts", Period: Every(time.Hour), Run: func(ctx context.Context) error {
		// In small parts, so readers never wait long. One part may read the whole table, which takes more
		// than the usual 10 seconds when it is large. An index on seen_at would slow every view instead.
		for {
			var deleted int64
			err := db.WithContext(ctx).Transaction(func(tx *gorm.DB) error {
				if err := tx.Exec("SET LOCAL statement_timeout = '5min'").Error; err != nil {
					return err
				}
				res := tx.Exec(`DELETE FROM post_seen WHERE ctid = ANY(ARRAY(
					SELECT ctid FROM post_seen WHERE seen_at < now() - interval '30 days' LIMIT 10000))`)
				deleted = res.RowsAffected
				return res.Error
			})
			if err != nil || deleted < 10000 {
				return err
			}
		}
	}}
}

// DeletedAccounts deletes accounts 30 days after their owner asked, as the Privacy page promises. It
// looks every hour, so a file that could not be deleted is tried again soon.
func DeletedAccounts(svc authsvciface.IAuthService) Job {
	return Job{Name: "delete accounts", Period: Every(time.Hour), Run: svc.DeleteDueAccounts}
}

// DeletedFiles deletes the files that migration 0025 lists. One that fails is tried after the others.
func DeletedFiles(db *gorm.DB, storage interface {
	Delete(ctx context.Context, objectName string) error
}) Job {
	return Job{Name: "delete files", Period: Every(time.Minute), Run: func(ctx context.Context) error {
		var names []string
		if err := db.WithContext(ctx).Raw("SELECT object_name FROM deleted_files ORDER BY tries, created_at LIMIT 500").Scan(&names).Error; err != nil {
			return err
		}
		var group errgroup.Group
		group.SetLimit(4)
		for _, name := range names {
			group.Go(func() error {
				if err := storage.Delete(ctx, name); err != nil {
					_ = db.WithContext(ctx).Exec("UPDATE deleted_files SET tries = tries + 1 WHERE object_name = ?", name).Error
					return fmt.Errorf("%s: %w", name, err)
				}
				return db.WithContext(ctx).Exec("DELETE FROM deleted_files WHERE object_name = ?", name).Error
			})
		}
		return group.Wait()
	}}
}

func EmailsAgain(svc emailsvciface.IEmailService) Job {
	return Job{Name: "send emails again", Period: Every(time.Hour), Run: svc.RetryLater}
}

// OldNotices deletes notices after half a year. Requests stay, because they wait for an answer.
func OldNotices(db *gorm.DB) Job {
	return Job{Name: "delete old notices", Period: Every(24 * time.Hour), Run: func(ctx context.Context) error {
		for {
			res := db.WithContext(ctx).Exec(`DELETE FROM notifications WHERE id = ANY(ARRAY(
				SELECT id FROM notifications WHERE created_at < now() - interval '180 days' AND type NOT IN (?, ?) LIMIT 10000))`,
				notificationmodel.TypeFollowRequest, notificationmodel.TypeCommunityRequest)
			if res.Error != nil || res.RowsAffected < 10000 {
				return res.Error
			}
		}
	}}
}

func OldSessions(sessions sessionrepoiface.ISessionRepository) Job {
	return Job{Name: "delete old sessions", Period: Every(time.Hour), Run: sessions.DeleteOld}
}

func VerificationCodes(svc verificationsvciface.IVerificationService) Job {
	return Job{Name: "delete old verification codes", Period: Every(time.Hour), Run: func(context.Context) error {
		_, err := svc.PurgeExpiredCodes()
		return err
	}}
}
