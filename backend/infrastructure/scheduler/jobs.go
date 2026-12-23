package scheduler

import (
	"context"
	"time"

	"gorm.io/gorm"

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

// WeeklyCounters starts the week counts of events and hashtags again.
func WeeklyCounters(db *gorm.DB) Job {
	return Job{Name: "weekly counters", Period: Weekly, Run: func(ctx context.Context) error {
		for _, table := range []string{"events", "hashtags"} {
			if err := db.WithContext(ctx).Exec(`UPDATE ` + table + `
				SET week_thread_count = 0, week_like_count = 0, week_repost_count = 0, week_share_count = 0
				WHERE (week_thread_count, week_like_count, week_repost_count, week_share_count) IS DISTINCT FROM (0, 0, 0, 0)`).Error; err != nil {
				return err
			}
		}
		return nil
	}}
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

func VerificationCodes(svc verificationsvciface.IVerificationService) Job {
	return Job{Name: "delete old verification codes", Period: Every(time.Hour), Run: func(context.Context) error {
		_, err := svc.PurgeExpiredCodes()
		return err
	}}
}
