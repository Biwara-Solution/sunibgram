//! Work on a timer. Each job runs once per period, on one server. A period that no server finished is
//! tried again every minute, also after a restart, so a job must be safe to repeat.

use std::{pin::Pin, sync::Arc, time::Duration};

use chrono::{DateTime, TimeDelta, Utc};
use sqlx::PgPool;
use tokio::sync::Semaphore;

use super::error::Result;
use crate::app::App;

/// Each running job holds one connection and works on another. More than two at once could take all
/// connections of a small pool and then wait for each other for ever.
const AT_ONCE: usize = 2;

pub type Running = Pin<Box<dyn Future<Output = Result<()>> + Send>>;

#[derive(Clone, Copy)]
pub struct Job {
    pub name: &'static str,
    pub every: Duration,
    pub run: fn(App) -> Running,
}

/// When the current period began.
fn period(every: Duration, now: DateTime<Utc>) -> DateTime<Utc> {
    let every = every.as_secs() as i64;
    DateTime::from_timestamp(now.timestamp().div_euclid(every) * every, 0).expect("a time near now")
}

pub fn start(app: &App, jobs: &'static [Job]) {
    let free = Arc::new(Semaphore::new(AT_ONCE));
    for job in jobs {
        let (app, free) = (app.clone(), free.clone());
        app.clone().tasks.spawn(async move {
            let mut minutes = tokio::time::interval(Duration::from_secs(60));
            loop {
                tokio::select! {
                    () = app.stopping.cancelled() => return,
                    _ = minutes.tick() => {}
                }
                let _turn = free.acquire().await;
                // In a task of its own, so a crash of one run does not end the timer.
                let running = app.clone();
                let run = tokio::spawn(async move { run_once(&running, job, Utc::now()).await });
                tokio::select! {
                    // Stopping undoes the claim, and another server starts the job again.
                    () = app.stopping.cancelled() => return,
                    result = run => match result {
                        Ok(Ok(_)) => {}
                        Ok(Err(_)) => tracing::error!("job {} failed", job.name),
                        Err(crash) => tracing::error!("job {} crashed: {crash}", job.name),
                    }
                }
            }
        });
    }
}

/// The lock and the record are in one transaction: when the job fails or the server stops, both are
/// undone and another server can take over.
pub async fn run_once(app: &App, job: &Job, now: DateTime<Utc>) -> Result<bool> {
    let mut claim = app.write.begin().await?;
    // The job works on its own connections, so this one waits.
    sqlx::query!("SET LOCAL idle_in_transaction_session_timeout = 0").execute(&mut *claim).await?;
    let claimed = sqlx::query!(
        "INSERT INTO job_runs AS j (name, ran_for)
         SELECT $1, $2 WHERE pg_try_advisory_xact_lock(hashtext('job:' || $1))
         ON CONFLICT (name) DO UPDATE SET ran_for = EXCLUDED.ran_for WHERE j.ran_for < EXCLUDED.ran_for",
        job.name,
        period(job.every, now)
    )
    .execute(&mut *claim)
    .await?;
    if claimed.rows_affected() == 0 {
        return Ok(false);
    }
    (job.run)(app.clone()).await?;
    claim.commit().await?;
    Ok(true)
}

/// The jobs that no server finished for more than two of their periods. After a start the jobs get ten
/// minutes to catch up.
pub async fn late(db: &PgPool, jobs: &[Job], running: Duration, now: DateTime<Utc>) -> Result<Vec<&'static str>> {
    if running < Duration::from_secs(10 * 60) {
        return Ok(Vec::new());
    }
    let runs = sqlx::query!("SELECT name, ran_for FROM job_runs").fetch_all(db).await?;
    let late = jobs.iter().filter(|job| {
        let due = period(job.every, now) - TimeDelta::from_std(job.every * 2).unwrap_or_default();
        !runs.iter().any(|run| run.name == job.name && run.ran_for >= due)
    });
    Ok(late.map(|job| job.name).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn periods_begin_at_whole_times() {
        let now = "2026-12-24T18:05:42Z".parse().unwrap();
        assert_eq!(period(Duration::from_secs(60), now).to_rfc3339(), "2026-12-24T18:05:00+00:00");
        assert_eq!(period(Duration::from_secs(86_400), now).to_rfc3339(), "2026-12-24T00:00:00+00:00");
    }
}
