package infrarepoShared

import (
	"context"

	"gorm.io/gorm"

	"github.com/sunibgram/infrastructure/cache"
)

// NotLeaving is true while the person in this column has not asked to delete their account. Every
// list that shows people, or something they made, needs it: a hidden account looks deleted to everyone.
// Write the column with its table, because users has a user_id as well.
func NotLeaving(person string) string {
	return `NOT EXISTS (SELECT 1 FROM users gone WHERE gone.user_id = ` + person + ` AND gone.delete_after IS NOT NULL)`
}

// WithoutLeaving is for Preload: the name of a hidden person stays empty.
func WithoutLeaving(db *gorm.DB) *gorm.DB {
	return db.Where("users.delete_after IS NULL")
}

// ForgetPeopleLists drops the cached lists that a person is in when they leave or come back.
func ForgetPeopleLists(ctx context.Context, c *cache.Cache) {
	if c == nil {
		return
	}
	_ = c.InvalidateTag(ctx, FollowListGlobalTag())
	InvalidateExploreCache(ctx, c)
}
