package emailuc_test

import (
	"context"
	"testing"
	"time"

	emailuc "github.com/sunibgram/application/usecase/email"
	"github.com/sunibgram/infrastructure/testdb"
)

func TestRetryLaterKeepsTheOrder(t *testing.T) {
	_, c := testdb.Open(t)
	ctx := context.Background()
	mail := emailuc.NewEmailService(nil, c)
	if err := mail.RetryLater(ctx); err != nil {
		t.Fatalf("with nothing to send: %v", err)
	}
	for _, name := range []string{"a", "b"} {
		if err := c.RPush(ctx, "email:later", name); err != nil {
			t.Fatal(err)
		}
	}
	if err := mail.RetryLater(ctx); err != nil {
		t.Fatal(err)
	}
	for _, want := range []string{`"a"`, `"b"`} {
		if got, err := c.BLPop(ctx, time.Second, "email:queue"); err != nil || got != want {
			t.Errorf("got %s (%v), want %s", got, err, want)
		}
	}
	if left, _ := c.Exists(ctx, "email:later"); left {
		t.Error("an email is still in the later list")
	}
}
