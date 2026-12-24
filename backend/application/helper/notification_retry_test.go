package helper

import (
	"errors"
	"testing"
	"time"
)

func TestNoticeIsTriedAgain(t *testing.T) {
	old := tryAgainAfter
	tryAgainAfter = []time.Duration{time.Millisecond, time.Millisecond}
	defer func() { tryAgainAfter = old }()
	for _, x := range []struct{ fails, want int }{{0, 1}, {1, 2}, {9, 3}} {
		tries := 0
		inBackground("test", func() error {
			tries++
			if tries <= x.fails {
				return errors.New("no database")
			}
			return nil
		})
		FinishNotices(time.Second)
		if tries != x.want {
			t.Errorf("%d failures: %d tries, want %d", x.fails, tries, x.want)
		}
	}
}
