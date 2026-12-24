package scheduler

import (
	"context"
	"time"

	"gorm.io/gorm"

	threadrepoiface "github.com/sunibgram/domain/repository/thread"
	authsvciface "github.com/sunibgram/domain/service/auth"
	notificationsvciface "github.com/sunibgram/domain/service/notification"
	verificationsvciface "github.com/sunibgram/domain/service/verification"
)

func FeedScores(db *gorm.DB) Job {
	// The raw score, without age: the ranking in for_you_rank.go applies the age when it reads.
	// Rows that did not change are skipped.
	const score = `(like_count + 3 * comment_count + 5 * repost_count + 4 * bookmark_count + 2 * share_count)::float`
	return Job{Name: "feed scores", Period: Every(time.Minute), Run: func(ctx context.Context) error {
		return db.WithContext(ctx).Exec(`UPDATE threads SET feed_score = ` + score + `
			WHERE created_at > now() - interval '7 days' AND feed_score IS DISTINCT FROM ` + score).Error
	}}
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
		// In small parts, so readers never wait long.
		for {
			res := db.WithContext(ctx).Exec(`DELETE FROM post_seen WHERE ctid = ANY(ARRAY(
				SELECT ctid FROM post_seen WHERE seen_at < now() - interval '30 days' LIMIT 10000))`)
			if res.Error != nil || res.RowsAffected < 10000 {
				return res.Error
			}
		}
	}}
}

// DeletedAccounts deletes accounts 30 days after their owner asked, as the Privacy page promises. It
// looks every hour, so a file that could not be deleted is tried again soon.
func DeletedAccounts(svc authsvciface.IAuthService) Job {
	return Job{Name: "delete accounts", Period: Every(time.Hour), Run: svc.DeleteDueAccounts}
}

func VerificationCodes(svc verificationsvciface.IVerificationService) Job {
	return Job{Name: "delete old verification codes", Period: Every(time.Hour), Run: func(context.Context) error {
		_, err := svc.PurgeExpiredCodes()
		return err
	}}
}
