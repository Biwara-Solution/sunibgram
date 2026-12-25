use super::*;

#[sqlx::test(migrations = "./migrations")]
async fn an_event_that_people_go_to_is_cancelled_and_any_other_is_deleted(db: PgPool) {
    let site = Site::new(db).await;
    let (organiser, going, admin) =
        (site.student("organiser").await, site.student("going").await, site.admin("boss").await);
    let mut events = Vec::new();
    for title in ["with people", "empty", "by admin"] {
        events.push(id(&make(&site, &organiser, Sent { title, ..Sent::default() }).await));
    }
    for event in [&events[0], &events[2]] {
        site.post(&format!("/api/events/{event}/join"), &going, Value::Null).await.ok();
    }
    let at = |event: &str| format!("/api/events/{event}");

    site.delete(&at(&events[0]), &going).await.refused(403, "not_your_event");
    site.delete(&at(&events[0]), &organiser).await.ok();
    site.delete(&at(&events[1]), &organiser).await.ok();
    site.delete(&at(&events[2]), &admin).await.ok();
    site.settled().await;

    assert_eq!(site.get(&at(&events[0]), &going).await.ok()["status"], "cancelled");
    site.get(&at(&events[1]), &organiser).await.refused(404, "event_not_found");
    site.get(&at(&events[2]), &going).await.refused(404, "event_not_found");
    assert_eq!(site.number("SELECT count(*) FROM deletions WHERE kind = 'event'").await, 3);
    let told = format!(
        "SELECT count(*) FROM notifications WHERE type = 'event_cancelled' AND recipient_user_id = {}",
        going.id
    );
    assert_eq!(site.number(&told).await, 1);
    // A cancelled one is gone when its organiser deletes it again.
    site.delete(&at(&events[0]), &organiser).await.ok();
    site.get(&at(&events[0]), &going).await.refused(404, "event_not_found");
}
