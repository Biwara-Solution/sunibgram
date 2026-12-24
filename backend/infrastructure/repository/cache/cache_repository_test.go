package cacherepo_test

import (
	"context"
	"testing"
	"time"

	cacherepo "github.com/sunibgram/infrastructure/repository/cache"
	"github.com/sunibgram/infrastructure/testdb"
)

func TestClearAllKeepsPeopleSignedIn(t *testing.T) {
	_, c := testdb.Open(t)
	ctx := context.Background()
	kept := []string{"session:a", "user_sessions:1", "ratelimit:login_fail:x", "email:queue"}
	for _, key := range append([]string{"thread:id:1", "tag:explore:global"}, kept...) {
		if err := c.Set(ctx, key, 1, time.Minute); err != nil {
			t.Fatal(err)
		}
	}
	if err := cacherepo.NewCacheRepository(c).ClearAll(); err != nil {
		t.Fatal(err)
	}
	for _, key := range kept {
		if found, _ := c.Exists(ctx, key); !found {
			t.Errorf("%s is gone", key)
		}
	}
	for _, key := range []string{"thread:id:1", "tag:explore:global"} {
		if found, _ := c.Exists(ctx, key); found {
			t.Errorf("%s is still there", key)
		}
	}
}
