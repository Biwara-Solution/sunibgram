package cacherepo

import (
	"context"
	"time"

	cacherepoiface "github.com/sunibgram/domain/repository/cache"
	"github.com/sunibgram/infrastructure/cache"
)

type CacheRepository struct {
	cache *cache.Cache
}

func NewCacheRepository(c *cache.Cache) cacherepoiface.ICacheRepository {
	return &CacheRepository{cache: c}
}

// ClearAll keeps what is not a copy of the database: without it waiting emails
// are lost and login limits start again.
func (r *CacheRepository) ClearAll() error {
	return r.cache.ClearExcept(context.Background(), "session:", "refresh:", "ratelimit:", "email:")
}

func (r *CacheRepository) MGet(ctx context.Context, keys []string) (map[string][]byte, error) {
	return r.cache.MGet(ctx, keys)
}

func (r *CacheRepository) FillMany(ctx context.Context, entries map[string]any, ttl time.Duration) error {
	return r.cache.FillMany(ctx, entries, ttl)
}

func (r *CacheRepository) Forget(ctx context.Context, keys ...string) error {
	return r.cache.Forget(ctx, keys...)
}
