use super::*;

#[sqlx::test(migrations = "./migrations")]
async fn going_is_counted_once_and_only_for_open_events(db: PgPool) {
    let site = Site::new(db).await;
    let (organiser, going) = (site.student("organiser").await, site.student("going").await);
    let event = id(&make(&site, &organiser, Sent::default()).await);
    let (join, leave) = (format!("/api/events/{event}/join"), format!("/api/events/{event}/leave"));
    let count = async || {
        let counted = site.number("SELECT participant_count::bigint FROM events").await;
        assert_eq!(counted, site.number("SELECT count(*) FROM event_participants").await);
        counted
    };

    let (a, b) = tokio::join!(site.post(&join, &going, Value::Null), site.post(&join, &going, Value::Null));
    a.ok();
    b.ok();
    assert_eq!(count().await, 1);
    assert_eq!(site.get(&format!("/api/events/{event}"), &going).await.ok()["is_joined"], true);
    site.delete(&leave, &going).await.ok();
    site.delete(&leave, &going).await.ok();
    assert_eq!(count().await, 0);

    // The organiser may open every one of their events, so only its state stands in the way.
    for status in ["pending", "revision", "declined", "cancelled"] {
        site.run(&format!("UPDATE events SET status = '{status}'")).await;
        site.post(&join, &organiser, Value::Null).await.refused(400, "event_not_open");
    }
    site.run(
        "UPDATE events SET status = 'approved', start_time = now() - interval '2 days',
            end_time = now() - interval '1 day'",
    )
    .await;
    site.post(&join, &going, Value::Null).await.refused(400, "event_over");
    assert_eq!(count().await, 0);
    send(&site, Method::PUT, &format!("/api/events/{event}"), &organiser, Sent::default(), &[])
        .await
        .refused(400, "event_closed");
}
