package scheduler

import (
	"context"
	"fmt"
	"log"
	"runtime/debug"
	"time"

	"gorm.io/gorm"
)

var campusTime = time.FixedZone("WIB", 7*60*60)

// Job runs once per period, on one server. A period that no server finished is tried again every
// minute, also after a restart, so a job must be safe to repeat.
type Job struct {
	Name   string
	Period func(now time.Time) time.Time // when the current period began
	Run    func(ctx context.Context) error
}

func Every(d time.Duration) func(time.Time) time.Time {
	return func(now time.Time) time.Time { return now.Truncate(d) }
}

// Weekly starts on Monday 00:00 campus time.
func Weekly(now time.Time) time.Time {
	now = now.In(campusTime)
	sinceMonday := (int(now.Weekday()) + 6) % 7
	return time.Date(now.Year(), now.Month(), now.Day()-sinceMonday, 0, 0, 0, 0, campusTime)
}

// Each running job holds one connection and works on another. More than two at once could take all
// connections of a small pool and then wait for each other for ever.
const atOnce = 2

func Start(ctx context.Context, db *gorm.DB, jobs ...Job) {
	free := make(chan struct{}, atOnce)
	for _, job := range jobs {
		go func() {
			ticker := time.NewTicker(time.Minute)
			defer ticker.Stop()
			for {
				free <- struct{}{}
				if _, err := runOnce(ctx, db, job, time.Now()); err != nil && ctx.Err() == nil {
					log.Printf("job %s failed: %v", job.Name, err)
				}
				<-free
				select {
				case <-ctx.Done():
					return
				case <-ticker.C:
				}
			}
		}()
	}
}

// Late names the jobs that no server finished for more than two of their periods.
func Late(ctx context.Context, db *gorm.DB, jobs []Job, running time.Duration, now time.Time) ([]string, error) {
	var runs []struct {
		Name   string
		RanFor time.Time
	}
	if err := db.WithContext(ctx).Raw("SELECT name, ran_for FROM job_runs").Scan(&runs).Error; err != nil {
		return nil, err
	}
	ranFor := map[string]time.Time{}
	for _, run := range runs {
		ranFor[run.Name] = run.RanFor
	}
	var late []string
	for _, job := range jobs {
		due := now
		for range 3 {
			due = job.Period(due.Add(-time.Nanosecond))
		}
		// After a stop or a first start the jobs get ten minutes to catch up.
		if running > 10*time.Minute && ranFor[job.Name].Before(due) {
			late = append(late, job.Name)
		}
	}
	return late, nil
}

// runOnce holds the lock and the record in one transaction: when the job fails or the server
// stops, both are undone and another server can take over.
func runOnce(ctx context.Context, db *gorm.DB, job Job, now time.Time) (ran bool, err error) {
	defer func() {
		if p := recover(); p != nil {
			ran, err = false, fmt.Errorf("panic: %v\n%s", p, debug.Stack())
		}
	}()
	err = db.WithContext(ctx).Transaction(func(tx *gorm.DB) error {
		// The job works on its own connections, so this one waits.
		if err := tx.Exec("SET LOCAL idle_in_transaction_session_timeout = 0").Error; err != nil {
			return err
		}
		claim := tx.Exec(`INSERT INTO job_runs AS j (name, ran_for)
			SELECT ?, ?::timestamptz WHERE pg_try_advisory_xact_lock(hashtext('job:' || ?))
			ON CONFLICT (name) DO UPDATE SET ran_for = EXCLUDED.ran_for WHERE j.ran_for < EXCLUDED.ran_for`,
			job.Name, job.Period(now), job.Name)
		if claim.Error != nil || claim.RowsAffected == 0 {
			return claim.Error
		}
		ran = true
		return job.Run(ctx)
	})
	return ran, err
}
