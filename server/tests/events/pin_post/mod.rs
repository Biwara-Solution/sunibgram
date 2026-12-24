use super::*;

#[sqlx::test(migrations = "./migrations")]
async fn only_the_organiser_pins_a_post_of_the_event(db: PgPool) {
    let site = Site::new(db).await;
    let (organiser, going) = (site.student("organiser").await, site.student("going").await);
    let event = id(&make(&site, &organiser, Sent::default()).await);
    let at = format!("/api/events/{event}");
    site.post(&format!("{at}/join"), &going, Value::Null).await.ok();
    let write = async |who, content: &str| {
        let fields = [("content", content), ("event_id", event.as_str())];
        post_id(&site.form(Method::POST, "/api/threads", Some(who), &fields, &[]).await.ok())
    };
    let older = write(&going, "older").await;
    let newer = write(&going, "newer").await;
    let outside = site.write_post(&organiser, "not of the event").await;
    let pin = |thread: i64| format!("{at}/threads/{thread}/pin");

    site.post(&pin(older), &going, Value::Null).await.refused(403, "not_your_event");
    site.post(&pin(outside), &organiser, Value::Null).await.refused(400, "not_in_event");
    site.post(&pin(999_999), &organiser, Value::Null).await.refused(404, "post_not_found");
    let version = site.get(&at, &organiser).await.ok()["version"].clone();
    site.post(&pin(older), &organiser, Value::Null).await.ok();
    site.post(&pin(older), &organiser, Value::Null).await.refused(400, "already_pinned");
    assert_eq!(site.get(&at, &organiser).await.ok()["version"], version, "a pin is no new text to approve");

    let posts = site.get(&format!("{at}/threads"), &going).await.ok();
    assert_eq!(crate::support::ids(&posts["data"], "id"), [older, newer]);
    assert_eq!(posts["data"][0]["pinned_by_event_admin"], true);
    site.delete(&format!("{at}/threads/{newer}/unpin"), &organiser).await.refused(400, "not_pinned");
    site.delete(&format!("{at}/threads/{older}/unpin"), &organiser).await.ok();
    site.run("UPDATE events SET status = 'pending'").await;
    site.post(&pin(older), &organiser, Value::Null).await.refused(400, "event_not_approved");
}
