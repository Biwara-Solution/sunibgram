package middleware

import (
	"testing"
	"time"
)

func TestNumbersLine(t *testing.T) {
	n := NewNumbers()
	if got := n.line(); got != "" {
		t.Errorf("quiet minute: %q", got)
	}
	for range 95 {
		n.add("GET /a", 200, 40*time.Millisecond)
	}
	for range 5 {
		n.add("GET /slow", 500, 4*time.Second)
	}
	want := "last minute: 100 requests, 5 failed, 95 of 100 within 50 ms, most time in GET /slow (5 times, 4000 ms each)"
	if got := n.line(); got != want {
		t.Errorf("got  %s\nwant %s", got, want)
	}
	n.add("GET /a", 200, 20*time.Second)
	if got, want := n.line(), "last minute: 1 requests, 0 failed, 95 of 100 over 10000 ms, most time in GET /a (1 times, 20000 ms each)"; got != want {
		t.Errorf("got %s", got)
	}
}
