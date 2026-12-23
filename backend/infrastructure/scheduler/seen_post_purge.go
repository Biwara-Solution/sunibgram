package scheduler

import (
	"context"
	"log"
	"time"

	"gorm.io/gorm"
)

// RunSeenPostPurge deletes who-saw-what 30 days after the last time, as the Privacy page promises.
func RunSeenPostPurge(ctx context.Context, db *gorm.DB) {
	ticker := time.NewTicker(time.Hour)
	defer ticker.Stop()
	for {
		// In small parts, so readers never wait long.
		for {
			res := db.WithContext(ctx).Exec(`DELETE FROM post_seen WHERE ctid = ANY(ARRAY(
				SELECT ctid FROM post_seen WHERE seen_at < now() - interval '30 days' LIMIT 10000))`)
			if res.Error != nil {
				log.Printf("seen posts not purged: %v", res.Error)
			}
			if res.Error != nil || res.RowsAffected < 10000 {
				break
			}
		}
		select {
		case <-ctx.Done():
			return
		case <-ticker.C:
		}
	}
}
