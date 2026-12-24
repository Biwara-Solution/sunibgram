package infrarepoShared

import (
	"context"

	"github.com/sunibgram/infrastructure/cache"
)

// InvalidateExploreCache drops the search pages of everyone: only for admin changes.
func InvalidateExploreCache(ctx context.Context, c *cache.Cache) {
	if c == nil {
		return
	}
	_ = c.InvalidateTag(ctx, ExploreGlobalTag())
}

// ForgetExploreOf drops the search pages of these people only. Everyone else sees the change within a minute.
func ForgetExploreOf(ctx context.Context, c *cache.Cache, viewerIDs ...uint) {
	if c == nil {
		return
	}
	for _, id := range viewerIDs {
		_ = c.InvalidateTag(ctx, ExploreViewerTag(id))
	}
}
