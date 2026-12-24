use super::*;

#[sqlx::test(migrations = "./migrations")]
async fn a_job_runs_once_a_period_and_again_when_it_failed(db: PgPool) {
    static RUNS: AtomicUsize = AtomicUsize::new(0);
    static BROKEN: AtomicUsize = AtomicUsize::new(1);
    let site = Site::new(db).await;
    let job = Job {
        name: "test",
        every: Duration::from_secs(60),
        run: |_| {
            Box::pin(async {
                if BROKEN.swap(0, Ordering::SeqCst) == 1 {
                    return Err(sqlx::Error::PoolClosed.into());
                }
                RUNS.fetch_add(1, Ordering::SeqCst);
                Ok(())
            })
        },
    };
    let now: DateTime<Utc> = "2026-12-24T18:05:10Z".parse().unwrap();
    assert!(run_once(&site.app, &job, now).await.is_err());
    assert_eq!(number(&site, "SELECT count(*) FROM job_runs").await, 0);
    let servers = join_all((0..4).map(|_| run_once(&site.app, &job, now))).await;
    assert_eq!(servers.into_iter().filter(|ran| *ran.as_ref().unwrap()).count(), 1);
    assert!(!run_once(&site.app, &job, now + TimeDelta::seconds(40)).await.unwrap());
    assert!(run_once(&site.app, &job, now + TimeDelta::seconds(50)).await.unwrap());
    assert!(!run_once(&site.app, &job, now).await.unwrap(), "a server with a slow clock repeats nothing");
    assert_eq!(RUNS.load(Ordering::SeqCst), 2);

    let jobs = [job, Job { name: "never", ..job }];
    let up = Duration::from_secs(600);
    let soon = now + TimeDelta::minutes(2);
    assert_eq!(late(site.db(), &jobs, up, soon).await.unwrap(), ["never"]);
    assert_eq!(late(site.db(), &jobs, up, now + TimeDelta::minutes(10)).await.unwrap(), ["test", "never"]);
    assert!(late(site.db(), &jobs, Duration::from_secs(599), soon).await.unwrap().is_empty());
}
