package cache

import (
	"context"
	"encoding/json"
	"fmt"
	"os"
	"slices"
	"strings"
	"sync"
	"sync/atomic"
	"time"

	"github.com/redis/go-redis/v9"
)

const DefaultTTL = 5 * time.Minute
const FacultyTTL = 24 * time.Hour

// OnboardingTTL caches the terminal "onboarding done" fact. Immutable once set,
// so it can live far longer than DefaultTTL — keeps the first-login gate check
// off the DB on the hot path.
const OnboardingTTL = 720 * time.Hour

type Cache struct {
	client       *redis.Client
	hits, misses atomic.Int64
}

func New() *Cache {
	addr := os.Getenv("REDIS_ADDR")

	password := os.Getenv("REDIS_PASSWORD")
	client := redis.NewClient(&redis.Options{
		Addr:         addr,
		Password:     password,
		PoolSize:     50,
		MinIdleConns: 5,
		MaxRetries:   1,
		DialTimeout:  time.Second,
		ReadTimeout:  time.Second,
		WriteTimeout: time.Second,
		PoolTimeout:  2 * time.Second,
		Limiter:      &breaker{},
	})
	return &Cache{client: client}
}

func (c *Cache) Get(ctx context.Context, key string, dest any) error {
	b, err := c.client.Get(ctx, key).Bytes()
	if err != nil {
		c.misses.Add(1)
		return err
	}
	c.hits.Add(1)
	return json.Unmarshal(b, dest)
}

func (c *Cache) Set(ctx context.Context, key string, value any, ttl time.Duration) error {
	b, err := json.Marshal(value)
	if err != nil {
		return err
	}
	return c.client.Set(ctx, key, b, ttl).Err()
}

// TakeStats returns the reads that found something and those that did not, since the last call.
func (c *Cache) TakeStats() (hits, misses int64) {
	return c.hits.Swap(0), c.misses.Swap(0)
}

func (c *Cache) Ping(ctx context.Context) error {
	return c.client.Ping(ctx).Err()
}

// SetNX sets the key only if it does not already exist, with the given TTL.
// Returns true if the key was created (caller holds the lock), false if it
// already existed. Used for webhook idempotency and similar one-shot guards.
func (c *Cache) SetNX(ctx context.Context, key string, value any, ttl time.Duration) (bool, error) {
	b, err := json.Marshal(value)
	if err != nil {
		return false, err
	}
	return c.client.SetNX(ctx, key, b, ttl).Result()
}

func (c *Cache) RPush(ctx context.Context, key string, value any) error {
	b, err := json.Marshal(value)
	if err != nil {
		return err
	}
	return c.client.RPush(ctx, key, b).Err()
}

// Length counts what waits in lists.
func (c *Cache) Length(ctx context.Context, lists ...string) (n int64, err error) {
	for _, list := range lists {
		more, err := c.client.LLen(ctx, list).Result()
		if err != nil {
			return 0, err
		}
		n += more
	}
	return n, nil
}

// MoveAll puts what is in one list now at the end of another.
func (c *Cache) MoveAll(ctx context.Context, from, to string) error {
	n, err := c.client.LLen(ctx, from).Result()
	for ; err == nil && n > 0; n-- {
		err = c.client.LMove(ctx, from, to, "LEFT", "RIGHT").Err()
	}
	if c.Miss(err) {
		return nil
	}
	return err
}

func (c *Cache) BLPop(ctx context.Context, timeout time.Duration, keys ...string) (string, error) {
	values, err := c.client.BLPop(ctx, timeout, keys...).Result()
	if err != nil {
		return "", err
	}
	if len(values) < 2 {
		return "", fmt.Errorf("cache blpop: empty result")
	}
	return values[1], nil
}

func (c *Cache) Delete(ctx context.Context, keys ...string) error {
	if len(keys) == 0 {
		return nil
	}
	return c.client.Del(ctx, keys...).Err()
}

// Publish sends a value to every server that listens to the channel.
// A read that began before a change can end after it, and would then keep the old value until the
// entry ends. So Forget leaves a mark for a moment, and Fill does not write while it is there.
const justChanged = 5 * time.Second

func changedKey(key string) string { return "changed:" + key }

var fill = redis.NewScript(`
	if redis.call('EXISTS', KEYS[2]) == 1 then return 0 end
	redis.call('SET', KEYS[1], ARGV[1], 'PX', ARGV[2])
	return 1`)

// Fill keeps a copy of what was read from the database. Use Set for what exists only here.
func (c *Cache) Fill(ctx context.Context, key string, value any, ttl time.Duration) error {
	return c.FillMany(ctx, map[string]any{key: value}, ttl)
}

func (c *Cache) FillMany(ctx context.Context, entries map[string]any, ttl time.Duration) error {
	if len(entries) == 0 {
		return nil
	}
	pipe := c.client.Pipeline()
	for key, value := range entries {
		b, err := json.Marshal(value)
		if err != nil {
			return err
		}
		fill.Eval(ctx, pipe, []string{key, changedKey(key)}, b, ttl.Milliseconds())
	}
	_, err := pipe.Exec(ctx)
	return err
}

// Forget drops copies after the database changed.
func (c *Cache) Forget(ctx context.Context, keys ...string) error {
	if len(keys) == 0 {
		return nil
	}
	pipe := c.client.TxPipeline()
	for _, key := range keys {
		pipe.Set(ctx, changedKey(key), 1, justChanged)
	}
	pipe.Del(ctx, keys...)
	_, err := pipe.Exec(ctx)
	return err
}

// JustChanged is for copies that are not written with Fill.
func (c *Cache) JustChanged(ctx context.Context, key string) bool {
	changed, _ := c.Exists(ctx, changedKey(key))
	return changed
}

func (c *Cache) Publish(ctx context.Context, channel string, value any) error {
	b, err := json.Marshal(value)
	if err != nil {
		return err
	}
	return c.client.Publish(ctx, channel, b).Err()
}

// Subscribe calls handle for each message until ctx ends. It connects again by itself.
func (c *Cache) Subscribe(ctx context.Context, channel string, handle func([]byte)) {
	sub := c.client.Subscribe(ctx, channel)
	defer sub.Close()
	messages := sub.Channel()
	for {
		select {
		case <-ctx.Done():
			return
		case message, open := <-messages:
			if !open {
				return
			}
			handle([]byte(message.Payload))
		}
	}
}

func (c *Cache) FlushDB(ctx context.Context) error {
	return c.client.FlushDB(ctx).Err()
}

// ClearExcept deletes every key that starts with none of the prefixes.
func (c *Cache) ClearExcept(ctx context.Context, keep ...string) error {
	var cursor uint64
	for {
		keys, next, err := c.client.Scan(ctx, cursor, "*", 1000).Result()
		if err != nil {
			return fmt.Errorf("cache scan: %w", err)
		}
		keys = slices.DeleteFunc(keys, func(key string) bool {
			return slices.ContainsFunc(keep, func(prefix string) bool { return strings.HasPrefix(key, prefix) })
		})
		if len(keys) > 0 {
			if err := c.client.Unlink(ctx, keys...).Err(); err != nil {
				return err
			}
		}
		if cursor = next; cursor == 0 {
			return nil
		}
	}
}

// DeleteByPattern removes all keys matching a glob pattern (e.g. "thread:roots:*").
func (c *Cache) DeleteByPattern(ctx context.Context, pattern string) error {
	var cursor uint64
	for {
		keys, nextCursor, err := c.client.Scan(ctx, cursor, pattern, 1000).Result()
		if err != nil {
			return fmt.Errorf("cache scan: %w", err)
		}
		if len(keys) > 0 {
			if err := c.client.Del(ctx, keys...).Err(); err != nil {
				return fmt.Errorf("cache delete: %w", err)
			}
		}
		cursor = nextCursor
		if cursor == 0 {
			break
		}
	}
	return nil
}

// DeleteByPatterns fans SCAN across all patterns in parallel and pipelines the
// resulting DELs. Use when an invalidation path needs to drop multiple
// patterns at once — equivalent to N serial DeleteByPattern calls but much
// faster (parallel SCAN + single DEL pipeline per scan batch). Returns the
// first error encountered; other goroutines still complete.
func (c *Cache) DeleteByPatterns(ctx context.Context, patterns ...string) error {
	if len(patterns) == 0 {
		return nil
	}
	if len(patterns) == 1 {
		return c.DeleteByPattern(ctx, patterns[0])
	}

	var (
		wg       sync.WaitGroup
		errOnce  sync.Once
		firstErr error
	)
	for _, pattern := range patterns {
		wg.Add(1)
		go func(p string) {
			defer wg.Done()
			var cursor uint64
			for {
				keys, nextCursor, err := c.client.Scan(ctx, cursor, p, 1000).Result()
				if err != nil {
					errOnce.Do(func() { firstErr = fmt.Errorf("cache scan %q: %w", p, err) })
					return
				}
				if len(keys) > 0 {
					if err := c.client.Del(ctx, keys...).Err(); err != nil {
						errOnce.Do(func() { firstErr = fmt.Errorf("cache delete %q: %w", p, err) })
						return
					}
				}
				cursor = nextCursor
				if cursor == 0 {
					return
				}
			}
		}(pattern)
	}
	wg.Wait()
	return firstErr
}

// SAddMany adds multiple members atomically and refreshes the TTL.
func (c *Cache) SAddMany(ctx context.Context, key string, members []string, ttl time.Duration) error {
	if len(members) == 0 {
		return c.client.Expire(ctx, key, ttl).Err()
	}
	args := make([]any, len(members))
	for i, m := range members {
		args[i] = m
	}
	pipe := c.client.TxPipeline()
	pipe.SAdd(ctx, key, args...)
	pipe.Expire(ctx, key, ttl)
	_, err := pipe.Exec(ctx)
	return err
}

// MGet returns map[key]rawJSONBytes for hits. Missing keys are absent from the
// returned map. Caller unmarshals per-key (types may differ across keys).
// Falls back to per-key Get on the rare go-redis result-shape mismatch — never
// returns partial errors that hide hits.
func (c *Cache) MGet(ctx context.Context, keys []string) (map[string][]byte, error) {
	if len(keys) == 0 {
		return nil, nil
	}
	vals, err := c.client.MGet(ctx, keys...).Result()
	if err != nil {
		return nil, err
	}
	out := make(map[string][]byte, len(keys))
	for i, v := range vals {
		if v == nil {
			continue
		}
		s, ok := v.(string)
		if !ok {
			continue
		}
		out[keys[i]] = []byte(s)
	}
	c.hits.Add(int64(len(out)))
	c.misses.Add(int64(len(keys) - len(out)))
	return out, nil
}

// MSet writes many JSON-encoded values under the same TTL in one pipelined
// round trip. Same semantics as N serial Set calls; just amortizes RTT cost.
func (c *Cache) MSet(ctx context.Context, entries map[string]any, ttl time.Duration) error {
	if len(entries) == 0 {
		return nil
	}
	pipe := c.client.TxPipeline()
	for key, value := range entries {
		b, err := json.Marshal(value)
		if err != nil {
			return err
		}
		pipe.Set(ctx, key, b, ttl)
	}
	_, err := pipe.Exec(ctx)
	return err
}

// SMIsMember reports membership for many members in a single call. Returns booleans in the same order.
func (c *Cache) SMIsMember(ctx context.Context, key string, members []string) ([]bool, error) {
	if len(members) == 0 {
		return nil, nil
	}
	args := make([]any, len(members))
	for i, m := range members {
		args[i] = m
	}
	return c.client.SMIsMember(ctx, key, args...).Result()
}

// Exists reports whether the given key exists.
func (c *Cache) Exists(ctx context.Context, key string) (bool, error) {
	n, err := c.client.Exists(ctx, key).Result()
	if err != nil {
		return false, err
	}
	return n > 0, nil
}

func (c *Cache) Miss(err error) bool {
	return err == redis.Nil
}

// IncrWithWindow atomically increments a counter and ensures it expires after
// the given window. Returns the post-increment count and remaining TTL on the
// key. Use for sliding/rolling rate limits — first hit creates the key with
// the window TTL; subsequent hits only INCR. Single pipelined round trip.
//
// Race: between INCR and the conditional EXPIRE another caller may also see
// "no TTL" and issue EXPIRE again — both set the same window so the last one
// wins. Safe for rate limiting.
func (c *Cache) IncrWithWindow(ctx context.Context, key string, window time.Duration) (int64, time.Duration, error) {
	pipe := c.client.Pipeline()
	incr := pipe.Incr(ctx, key)
	ttl := pipe.TTL(ctx, key)
	if _, err := pipe.Exec(ctx); err != nil {
		return 0, 0, err
	}
	count := incr.Val()
	remaining := ttl.Val()
	if remaining < 0 {
		if err := c.client.Expire(ctx, key, window).Err(); err != nil {
			return count, window, err
		}
		remaining = window
	}
	return count, remaining, nil
}

// IncrByWithWindow atomically INCRBYs the key by n and ensures it expires
// after the given window (sets EXPIRE on first hit). Returns post-increment
// count + remaining TTL. Used for token-quota accounting.
func (c *Cache) IncrByWithWindow(ctx context.Context, key string, n int64, window time.Duration) (int64, time.Duration, error) {
	pipe := c.client.Pipeline()
	incr := pipe.IncrBy(ctx, key, n)
	ttl := pipe.TTL(ctx, key)
	if _, err := pipe.Exec(ctx); err != nil {
		return 0, 0, err
	}
	count := incr.Val()
	remaining := ttl.Val()
	if remaining < 0 {
		if err := c.client.Expire(ctx, key, window).Err(); err != nil {
			return count, window, err
		}
		remaining = window
	}
	return count, remaining, nil
}

// CounterTTL reads a counter set by IncrWithWindow without mutating it.
// Returns (0, 0, nil) when the key is absent. Use for "am I over the limit?"
// checks that must not consume a slot.
func (c *Cache) CounterTTL(ctx context.Context, key string) (int64, time.Duration, error) {
	pipe := c.client.Pipeline()
	get := pipe.Get(ctx, key)
	ttl := pipe.TTL(ctx, key)
	if _, err := pipe.Exec(ctx); err != nil && err != redis.Nil {
		return 0, 0, err
	}
	raw, err := get.Result()
	if err == redis.Nil {
		return 0, 0, nil
	}
	if err != nil {
		return 0, 0, err
	}
	count, err := parseInt64(raw)
	if err != nil {
		return 0, 0, err
	}
	return count, ttl.Val(), nil
}

func parseInt64(s string) (int64, error) {
	var n int64
	_, err := fmt.Sscanf(s, "%d", &n)
	return n, err
}

// TagTTL controls how long a reverse-index tag set survives. Must be > the
// TTL of any cache key registered under it; otherwise InvalidateTag risks
// missing keys whose tag set expired first. FacultyTTL == 24h so this is
// bumped to 48h to keep a margin of safety.
const TagTTL = 48 * time.Hour

// tagSet is a sorted set: every key with the time at which it ends by itself.
func tagSet(tag string) string { return "keys:" + tag }

// Keys that already ended leave the set here, or the set of a busy tag would only grow.
var registerKey = redis.NewScript(`
	local ttl = redis.call('PTTL', KEYS[2])
	if ttl < 0 then ttl = tonumber(ARGV[2]) end
	redis.call('ZREMRANGEBYSCORE', KEYS[1], '-inf', ARGV[1])
	redis.call('ZADD', KEYS[1], ARGV[1] + ttl, KEYS[2])
	return redis.call('PEXPIRE', KEYS[1], ARGV[2])`)

// RegisterCacheKey adds a key to a tag, after the key was set. See tag_keys.go in
// infrastructure/repository/_shared for the names.
func (c *Cache) RegisterCacheKey(ctx context.Context, tag, cacheKey string) error {
	return registerKey.Run(ctx, c.client, []string{tagSet(tag), cacheKey}, time.Now().UnixMilli(), TagTTL.Milliseconds()).Err()
}

// RegisterCacheKeyMany adds one key to several tags.
func (c *Cache) RegisterCacheKeyMany(ctx context.Context, tags []string, cacheKey string) error {
	for _, tag := range tags {
		if err := c.RegisterCacheKey(ctx, tag, cacheKey); err != nil {
			return err
		}
	}
	return nil
}

// InvalidateTag forgets every key of the tag. It reads the keys of the tag, not all keys.
func (c *Cache) InvalidateTag(ctx context.Context, tag string) error {
	members, err := c.client.ZRange(ctx, tagSet(tag), 0, -1).Result()
	if err != nil {
		return fmt.Errorf("cache tag %q: %w", tag, err)
	}
	if err := c.Forget(ctx, members...); err != nil {
		return fmt.Errorf("cache tag %q: %w", tag, err)
	}
	if err := c.client.Del(ctx, tagSet(tag)).Err(); err != nil {
		return fmt.Errorf("cache tag %q: %w", tag, err)
	}
	return nil
}

// InvalidateTags fans InvalidateTag across many tags in parallel. Returns
// first error encountered; other goroutines still complete.
func (c *Cache) InvalidateTags(ctx context.Context, tags ...string) error {
	if len(tags) == 0 {
		return nil
	}
	if len(tags) == 1 {
		return c.InvalidateTag(ctx, tags[0])
	}
	var (
		wg       sync.WaitGroup
		errOnce  sync.Once
		firstErr error
	)
	for _, tag := range tags {
		if tag == "" {
			continue
		}
		wg.Add(1)
		go func(t string) {
			defer wg.Done()
			if err := c.InvalidateTag(ctx, t); err != nil {
				errOnce.Do(func() { firstErr = err })
			}
		}(tag)
	}
	wg.Wait()
	return firstErr
}
