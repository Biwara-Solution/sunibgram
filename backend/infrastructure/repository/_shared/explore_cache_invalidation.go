package infrarepoShared

import (
	"context"

	"github.com/sunibgram/infrastructure/cache"
)

func InvalidateExploreCache(ctx context.Context, c *cache.Cache) {
	if c == nil {
		return
	}
	_ = c.InvalidateTag(ctx, ExploreGlobalTag())
}
