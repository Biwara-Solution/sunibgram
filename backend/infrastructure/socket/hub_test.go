package socket

import (
	"context"
	"strings"
	"testing"
	"time"

	"github.com/sunibgram/infrastructure/testdb"
)

func next(t *testing.T, messages <-chan []byte) (string, bool) {
	t.Helper()
	select {
	case m, open := <-messages:
		return string(m), open
	case <-time.After(2 * time.Second):
		t.Fatal("nothing arrived")
		return "", false
	}
}

func TestEventsReachPeopleOnEveryServer(t *testing.T) {
	_, c := testdb.Open(t)
	ctx, stop := context.WithCancel(context.Background())
	defer stop()
	serverA, serverB := NewHub(ctx, c), NewHub(ctx, c)
	time.Sleep(300 * time.Millisecond) // both are listening now

	here, leave := serverA.Connect(1, "phone")
	there, _ := serverB.Connect(1, "laptop")
	other, _ := serverB.Connect(2, "other")

	serverA.Send([]uint{1}, "message:new", map[string]int{"chat_id": 5})
	for name, messages := range map[string]<-chan []byte{"same server": here, "other server": there} {
		if m, _ := next(t, messages); m != `{"data":{"chat_id":5},"event":"message:new"}` {
			t.Errorf("%s: got %s", name, m)
		}
	}

	serverA.EndSessions("laptop")
	if _, open := next(t, there); open {
		t.Error("a signed-out session is still connected on the other server")
	}
	serverB.Send([]uint{1, 2}, "x", nil)
	if m, _ := next(t, here); !strings.Contains(m, `"x"`) {
		t.Errorf("got %s", m)
	}
	if len(here) != 0 || len(other) != 1 {
		t.Errorf("want one copy each, %d and %d are waiting", len(here), len(other))
	}
	leave()
	leave()
	serverA.Send([]uint{1}, "x", nil) // nobody left, must not panic
}

func TestSlowConnectionIsClosedAndDoesNotHoldUpOthers(t *testing.T) {
	_, c := testdb.Open(t)
	ctx, stop := context.WithCancel(context.Background())
	defer stop()
	hub := NewHub(ctx, c)
	slow, _ := hub.Connect(1, "slow")
	for i := 0; i < maxWaiting+1; i++ {
		hub.Send([]uint{1}, "x", nil)
	}
	fresh, _ := hub.Connect(1, "fresh")
	hub.Send([]uint{1}, "y", nil)
	if m, _ := next(t, fresh); !strings.Contains(m, `"y"`) {
		t.Errorf("got %s", m)
	}
	count := 0
	for range slow {
		count++
	}
	if count != maxWaiting {
		t.Errorf("slow connection got %d messages before it was closed, want %d", count, maxWaiting)
	}
}
