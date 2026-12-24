package scheduler

import (
	"context"
	"errors"
	"sync"
	"sync/atomic"
	"testing"
	"time"

	"github.com/sunibgram/infrastructure/testdb"
)

func TestWeeklyStartsOnMondayCampusTime(t *testing.T) {
	monday := time.Date(2026, 12, 21, 0, 0, 0, 0, campusTime)
	for _, now := range []time.Time{
		monday,
		time.Date(2026, 12, 20, 17, 0, 0, 0, time.UTC), // Monday 00:00 in Jakarta
		time.Date(2026, 12, 27, 23, 59, 0, 0, campusTime),
	} {
		if got := Weekly(now); !got.Equal(monday) {
			t.Errorf("%s: week began %s", now, got)
		}
	}
	if got := Weekly(monday.Add(-time.Second)); !got.Equal(monday.AddDate(0, 0, -7)) {
		t.Errorf("Sunday evening belongs to the week before, got %s", got)
	}
}

func TestOneServerRunsEachPeriod(t *testing.T) {
	db, _ := testdb.Open(t)
	ctx := context.Background()
	now := time.Date(2026, 12, 24, 10, 0, 30, 0, time.UTC)
	var runs atomic.Int32
	job := Job{Name: "test", Period: Every(time.Hour), Run: func(context.Context) error {
		runs.Add(1)
		time.Sleep(100 * time.Millisecond)
		return nil
	}}
	var servers sync.WaitGroup
	for range 5 {
		servers.Add(1)
		go func() {
			defer servers.Done()
			if _, err := runOnce(ctx, db, job, now); err != nil {
				t.Error(err)
			}
		}()
	}
	servers.Wait()
	if _, err := runOnce(ctx, db, job, now.Add(20*time.Minute)); err != nil {
		t.Fatal(err)
	}
	if runs.Load() != 1 {
		t.Errorf("ran %d times in one hour", runs.Load())
	}

	// A failed run is not recorded, so the next try does it.
	broken := job
	broken.Run = func(context.Context) error { return errors.New("broken") }
	later := now.Add(time.Hour)
	if _, err := runOnce(ctx, db, broken, later); err == nil {
		t.Error("the error is lost")
	}
	if ran, err := runOnce(ctx, db, job, later); err != nil || !ran {
		t.Errorf("after a failure: ran=%v err=%v", ran, err)
	}
}

func TestWeeklyCounters(t *testing.T) {
	db, _ := testdb.Open(t)
	if err := db.Exec("INSERT INTO users (user_id, name, user_name, email, password, role_id) VALUES (1, 'a', 'a', 'a@binus.ac.id', 'x', 1)").Error; err != nil {
		t.Fatal(err)
	}
	if err := db.Exec("INSERT INTO events (id, user_id, title, start_time, end_time, week_share_count, week_like_count) VALUES ('a', 1, 'a', now(), now(), 3, 1), ('b', 1, 'b', now(), now(), 0, 0)").Error; err != nil {
		t.Fatal(err)
	}
	if err := WeeklyCounters(db).Run(context.Background()); err != nil {
		t.Fatal(err)
	}
	var left int64
	db.Raw("SELECT count(*) FROM events WHERE week_share_count + week_like_count > 0").Scan(&left)
	if left != 0 {
		t.Errorf("%d events keep last week's counts", left)
	}
}
