package scheduler

import (
	"context"
	"log"
	"time"

	"gorm.io/gorm"
)

type FeedScoreScheduler struct {
	db *gorm.DB
}

func NewFeedScoreScheduler(db *gorm.DB) *FeedScoreScheduler {
	return &FeedScoreScheduler{db: db}
}

func (s *FeedScoreScheduler) Start(ctx context.Context) {
	go func() {
		s.run()
		ticker := time.NewTicker(1 * time.Minute)
		defer ticker.Stop()
		for {
			select {
			case <-ctx.Done():
				return
			case <-ticker.C:
				s.run()
			}
		}
	}()
}

func (s *FeedScoreScheduler) run() {
	// feed_score stores RAW weighted engagement (no decay). Read-time decay
	// is the only decay applied, see for_you_rank.go. Storing the raw signal lets every feed
	// variant (For You, trending, search) apply its own decay curve without
	// re-running the scheduler, and keeps the stored value interpretable.
	//
	// IS DISTINCT FROM skips WAL writes for rows whose raw score did not move
	// since the last tick — most cold threads stay constant after their first
	// minute of life.
	const score = `(like_count + 3 * comment_count + 5 * repost_count + 4 * bookmark_count + 2 * share_count)::float`
	if err := s.db.Exec(`UPDATE threads SET feed_score = ` + score + `
		WHERE created_at > now() - interval '7 days' AND feed_score IS DISTINCT FROM ` + score).Error; err != nil {
		log.Printf("feed score recompute failed: %v", err)
	}
}
