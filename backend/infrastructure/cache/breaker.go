package cache

import (
	"context"
	"errors"
	"sync/atomic"
	"time"

	"github.com/redis/go-redis/v9"
)

var errRedisDown = errors.New("redis: unavailable, skipped")

// breaker stops calling Redis for a moment after repeated failures, so an outage costs
// each request nothing instead of one timeout per cache read.
type breaker struct {
	failures  atomic.Int64
	openUntil atomic.Int64
}

const (
	breakerFailures = 10
	breakerPause    = 3 * time.Second
)

func (b *breaker) Allow() error {
	if time.Now().UnixNano() < b.openUntil.Load() {
		return errRedisDown
	}
	return nil
}

func (b *breaker) ReportResult(err error) {
	var reply redis.Error // an answer from Redis, including "no such key", means it is up
	if err == nil || errors.As(err, &reply) || errors.Is(err, context.Canceled) {
		b.failures.Store(0)
		return
	}
	if b.failures.Add(1) >= breakerFailures {
		b.failures.Store(0)
		b.openUntil.Store(time.Now().Add(breakerPause).UnixNano())
	}
}
