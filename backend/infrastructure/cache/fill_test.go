package cache_test

import (
	"context"
	"testing"
	"time"

	"github.com/sunibgram/infrastructure/testdb"
)

func TestAnOldReadDoesNotComeBack(t *testing.T) {
	_, c := testdb.Open(t)
	ctx := context.Background()
	got := func(key string) (value string) {
		_ = c.Get(ctx, key, &value)
		return value
	}
	must := func(err error) {
		t.Helper()
		if err != nil {
			t.Fatal(err)
		}
	}
	must(c.Fill(ctx, "a", "old", time.Minute))
	must(c.RegisterCacheKey(ctx, "list", "a"))
	if got("a") != "old" {
		t.Fatal("not kept")
	}
	for name, forget := range map[string]func() error{
		"by key": func() error { return c.Forget(ctx, "a") },
		"by tag": func() error { return c.InvalidateTag(ctx, "list") },
	} {
		_ = c.Delete(ctx, "changed:a")
		must(c.Fill(ctx, "a", "old", time.Minute))
		must(c.RegisterCacheKey(ctx, "list", "a"))
		must(forget())
		must(c.FillMany(ctx, map[string]any{"a": "old", "b": "new"}, time.Minute)) // read before the change, written after it
		if got("a") != "" || got("b") != "new" {
			t.Errorf("%s: a is %q, b is %q", name, got("a"), got("b"))
		}
	}
	must(c.InvalidateTag(ctx, "nothing in it"))
}

// The keys of a tag that ended by themselves must not stay in its set for days.
func TestTagForgetsKeysThatEnded(t *testing.T) {
	_, c := testdb.Open(t)
	ctx := context.Background()
	for _, key := range []string{"one", "two", "three"} {
		if err := c.Fill(ctx, key, 1, 50*time.Millisecond); err != nil {
			t.Fatal(err)
		}
		if err := c.RegisterCacheKey(ctx, "list", key); err != nil {
			t.Fatal(err)
		}
		time.Sleep(80 * time.Millisecond)
	}
	if n, err := c.TagSize(ctx, "list"); err != nil || n != 1 {
		t.Errorf("%d keys in the set, want only the last (%v)", n, err)
	}
}
