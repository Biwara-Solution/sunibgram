use super::*;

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
