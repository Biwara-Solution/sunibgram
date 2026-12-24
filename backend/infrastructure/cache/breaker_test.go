package cache

import (
	"errors"
	"testing"

	"github.com/redis/go-redis/v9"
)

func TestBreakerPausesAfterRepeatedFailures(t *testing.T) {
	var b breaker
	for i := 0; i < breakerFailures-1; i++ {
		b.ReportResult(errors.New("dial tcp: refused"))
	}
	b.ReportResult(redis.Nil) // a missing key is a working Redis
	for i := 0; i < breakerFailures-1; i++ {
		b.ReportResult(errors.New("dial tcp: refused"))
	}
	if b.Allow() != nil {
		t.Fatal("paused too early")
	}
	b.ReportResult(errors.New("dial tcp: refused"))
	if b.Allow() == nil {
		t.Fatal("must pause after repeated failures")
	}
}
