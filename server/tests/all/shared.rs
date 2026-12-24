//! What every part uses: copies in Redis, timed jobs, uploads, limits and the emails that wait.

use std::{
    sync::atomic::{AtomicUsize, Ordering},
    time::Duration,
};

use axum::{
    body::Body,
    extract::Request,
    http::{Method, header},
};
use chrono::{DateTime, TimeDelta, Utc};
use futures_util::future::join_all;
use serde_json::{Value, json};
use sqlx::PgPool;
use sunibgram::core::{
    files,
    jobs::{Job, late, run_once},
};
use tokio_util::{sync::CancellationToken, task::TaskTracker};

use crate::{
    posts::number,
    site::{ORIGIN, Site},
};

const MINUTES: Duration = Duration::from_secs(5 * 60);

#[sqlx::test(migrations = "./migrations")]
async fn a_read_that_began_before_a_change_does_not_bring_the_old_value_back(db: PgPool) {
    let site = Site::new(db).await;
    let cache = &site.app.cache;
    let get = async |key: &str| cache.get::<i64>(key).await;
    cache.fill("kept", &1, MINUTES).await;
    assert_eq!(get("kept").await, Some(1));
    cache.forget(&["kept"]).await;
    cache.fill("kept", &1, MINUTES).await;
    assert_eq!(get("kept").await, None);

    cache.fill("one", &1, MINUTES).await;
    cache.fill("two", &2, MINUTES).await;
    cache.fill("other", &3, MINUTES).await;
    cache.tag("one", &["people".into()]).await;
    cache.tag("two", &["people".into()]).await;
    cache.forget_tags(&["people".into()]).await;
    assert_eq!((get("one").await, get("two").await, get("other").await), (None, None, Some(3)));

    assert!(cache.set_new("new", &1, MINUTES).await.unwrap());
    assert!(!cache.set_new("new", &2, MINUTES).await.unwrap());
    let counts = join_all((0..20).map(|_| cache.count("counter", 1, MINUTES))).await;
    let most = counts.into_iter().map(|count| count.unwrap().0).max();
    assert_eq!(most, Some(20));
}

#[sqlx::test(migrations = "./migrations")]
async fn a_long_shared_list_is_read_once_and_a_short_one_each_time(db: PgPool) {
    static READS: AtomicUsize = AtomicUsize::new(0);
    let site = Site::new(db).await;
    let ask = |key: &'static str, length: i64| {
        site.app.cache.shared_list(key, MINUTES, async move || {
            READS.fetch_add(1, Ordering::SeqCst);
            tokio::task::yield_now().await;
            Ok::<_, ()>((0..length).collect())
        })
    };
    let lists = join_all((0..10).map(|_| ask("long", 20))).await;
    assert!(lists.iter().all(|list| list.as_ref().unwrap().len() == 20));
    ask("long", 20).await.unwrap();
    assert_eq!(READS.load(Ordering::SeqCst), 1);
    ask("short", 19).await.unwrap();
    ask("short", 19).await.unwrap();
    assert_eq!(READS.load(Ordering::SeqCst), 3);
}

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

#[sqlx::test(migrations = "./migrations")]
async fn a_file_is_deleted_only_after_its_row_is_gone(db: PgPool) {
    let site = Site::new(db).await;
    let ana = site.student("ana").await;
    let picture = crate::site::photo();
    let form = site.form(Method::POST, "/api/threads", Some(&ana), &[], &[("files", "a.png", &picture)]).await;
    let post = crate::site::post_id(&form.ok());
    files::delete_waiting(site.app.clone()).await.unwrap();
    assert_eq!(site.stored.names().len(), 1);
    site.delete(&format!("/api/threads/{post}"), &ana).await.ok();
    assert_eq!(number(&site, "SELECT count(*) FROM deleted_files").await, 1);
    assert_eq!(site.stored.names().len(), 1, "the job deletes it, not the request");
    files::delete_waiting(site.app.clone()).await.unwrap();
    assert!(site.stored.names().is_empty());
    assert_eq!(number(&site, "SELECT count(*) FROM deleted_files").await, 0);
}

#[sqlx::test(migrations = "./migrations")]
async fn a_body_without_a_length_or_too_large_is_refused(db: PgPool) {
    let site = Site::new(db).await;
    let ana = site.student("ana").await;
    let request = |kind: &str, size: u64, chunked: bool| {
        let mut request = Request::builder()
            .method(Method::POST)
            .uri("/api/threads")
            .header(header::ORIGIN, ORIGIN)
            .header(header::AUTHORIZATION, format!("Bearer {}", ana.token))
            .header(header::CONTENT_TYPE, kind);
        request = if chunked {
            request.header(header::TRANSFER_ENCODING, "chunked")
        } else {
            request.header(header::CONTENT_LENGTH, size)
        };
        site.ask(request.body(Body::empty()).unwrap())
    };
    let form = "multipart/form-data; boundary=x";
    request(form, 0, true).await.refused(411, "length_required");
    request(form, (25 << 20) + 1, false).await.refused(413, "file_too_large");
    request("application/json", (1 << 20) + 1, false).await.refused(413, "file_too_large");

    // A gibibyte of uploads a day for each person.
    let day = Duration::from_secs(24 * 60 * 60);
    let key = format!("ratelimit:user_upload:{}", ana.id);
    site.app.cache.count(&key, 1 << 30, day).await.unwrap();
    let picture = crate::site::photo();
    let form = site.form(Method::POST, "/api/threads", Some(&ana), &[], &[("files", "a.png", &picture)]).await;
    form.refused(429, "too_many");
    assert!(site.stored.names().is_empty());
}

#[sqlx::test(migrations = "./migrations")]
async fn a_person_makes_240_changes_a_minute_and_reads_without_end(db: PgPool) {
    let site = Site::new(db).await;
    let ana = site.student("ana").await;
    let key = format!("ratelimit:user_write:{}", ana.id);
    let used: i64 = site.app.cache.count(&key, 0, Duration::from_secs(60)).await.unwrap().0;
    site.app.cache.count(&key, 239 - used, Duration::from_secs(60)).await.unwrap();
    let theme = json!({ "user_theme": "black" });
    site.put("/api/user-settings/me/theme", &ana, theme.clone()).await.ok();
    site.put("/api/user-settings/me/theme", &ana, theme).await.refused(429, "too_many");
    site.get("/api/user-settings/me", &ana).await.ok();
}

#[sqlx::test(migrations = "./migrations")]
async fn an_email_that_cannot_be_sent_waits_and_an_old_one_is_given_up(db: PgPool) {
    let site = Site::new(db).await;
    let client = redis::Client::open(format!("redis://{}", site.app.config.redis_addr)).unwrap();
    let mut redis = client.get_multiplexed_async_connection().await.unwrap();
    let email = |subject: &str, tries: u32, since: TimeDelta, until: Option<TimeDelta>| {
        let now = Utc::now();
        json!({ "to": "ana@binus.ac.id", "subject": subject, "body": "", "tries": tries,
            "since": now - since, "until": until.map(|until| now + until) })
        .to_string()
    };
    let waiting = [
        email("expired code", 0, TimeDelta::hours(1), Some(-TimeDelta::minutes(1))),
        email("old", 23, TimeDelta::days(4), None),
        email("recent", 23, TimeDelta::hours(1), None),
    ];
    let _: () = redis::cmd("RPUSH").arg("email:queue").arg(&waiting).query_async(&mut redis).await.unwrap();
    assert_eq!(site.app.mail.waiting().await, Some(3));

    let (tasks, stopping) = (TaskTracker::new(), CancellationToken::new());
    site.app.mail.start(&tasks, &stopping);
    let subjects = async || {
        let emails = site.emails().await;
        emails.iter().map(|email| email["subject"].as_str().unwrap().to_owned()).collect::<Vec<_>>()
    };
    tokio::time::timeout(Duration::from_secs(20), async {
        loop {
            let later: i64 = redis::cmd("LLEN").arg("email:later").query_async(&mut redis).await.unwrap();
            if later == 1 && site.app.mail.waiting().await == Some(1) {
                break;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    })
    .await
    .expect("the workers take the emails");
    stopping.cancel();
    tasks.close();
    tasks.wait().await;
    assert_eq!(subjects().await, ["recent"]);

    site.app.mail.retry_later().await.unwrap();
    let queued: Vec<String> =
        redis::cmd("LRANGE").arg("email:queue").arg(0).arg(-1).query_async(&mut redis).await.unwrap();
    assert_eq!(queued.len(), 1);
    assert_eq!(serde_json::from_str::<Value>(&queued[0]).unwrap()["tries"], 0);
}
