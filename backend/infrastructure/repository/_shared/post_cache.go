package infrarepoShared

import (
	"context"
	"fmt"
	"strings"

	"gorm.io/gorm"

	"github.com/sunibgram/infrastructure/cache"
)

// PostKey is the only cache entry that holds a post. Lists hold ids, so a change to a post
// deletes this one key and every list shows the new version.
func PostKey(threadID uint) string {
	return fmt.Sprintf("thread:id:%d", threadID)
}

func ForgetPosts(ctx context.Context, c *cache.Cache, threadIDs ...uint) {
	if c == nil || len(threadIDs) == 0 {
		return
	}
	keys := make([]string, len(threadIDs))
	for i, id := range threadIDs {
		keys[i] = PostKey(id)
	}
	_ = c.Delete(ctx, keys...)
}

// ForgetRecentPosts drops cached posts that show a name that changed: a person, a community or
// an event. Older posts correct themselves when their cache entry expires.
func ForgetRecentPosts(ctx context.Context, db *gorm.DB, c *cache.Cache, where string, args ...any) {
	ForgetPosts(ctx, c, RecentPosts(ctx, db, where, args...)...)
}

// RecentPosts finds the posts for ForgetPosts. Before a delete, because afterwards they cannot be found.
func RecentPosts(ctx context.Context, db *gorm.DB, where string, args ...any) []uint {
	var ids []uint
	db.WithContext(ctx).Table("threads").Where(where, args...).
		Order("created_at DESC, thread_id DESC").Limit(500).Pluck("thread_id", &ids)
	return ids
}

// LikePattern matches text that contains the query, with LIKE wildcards in it taken literally.
func LikePattern(query string) string {
	return "%" + EscapeLike(query) + "%"
}

func EscapeLike(text string) string {
	return strings.NewReplacer(`\`, `\\`, `%`, `\%`, `_`, `\_`).Replace(text)
}
