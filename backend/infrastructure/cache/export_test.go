package cache

import "context"

func (c *Cache) TagSize(ctx context.Context, tag string) (int64, error) {
	return c.client.ZCard(ctx, tagSet(tag)).Result()
}
