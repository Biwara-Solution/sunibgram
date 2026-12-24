use super::*;

#[sqlx::test(migrations = "./migrations")]
async fn an_official_event_waits_and_an_edit_brings_it_back_to_the_admin(db: PgPool) {
    let site = Site::new(db).await;
    let (organiser, admin) = (site.student("organiser").await, site.admin("boss").await);
    let official = || Sent { kind: "official", ..Sent::default() };

    send(&site, Method::POST, "/api/events", &organiser, official(), &[]).await.refused(400, "document_required");
    let open = make(&site, &organiser, Sent::default()).await;
    assert_eq!(open["status"], "approved");
    let event = make(&site, &organiser, official()).await;
    assert_eq!(event["status"], "pending");
    let event = id(&event);
    let at = format!("/api/events/{event}");
    let status = async || site.get(&at, &organiser).await.ok();

    let old = site.get(&at, &admin).await.ok()["version"].clone();
    send(&site, Method::PUT, &at, &organiser, official(), &[]).await.ok();
    site.patch(&format!("{at}/approve"), &admin, json!({ "version": old })).await.refused(400, "event_changed");
    approve(&site, &admin, &event).await;
    let new = status().await["version"].clone();
    site.patch(&format!("{at}/approve"), &admin, json!({ "version": new })).await.refused(400, "event_answered");
    site.patch(&format!("{at}/decline"), &admin, json!({ "reason": "no" })).await.refused(400, "event_answered");

    site.patch(&format!("{at}/revision"), &admin, json!({ "note": " " })).await.refused(400, "note_required");
    site.patch(&format!("{at}/revision"), &admin, json!({ "note": "a".repeat(1001) }))
        .await
        .refused(400, "note_too_long");
    site.patch(&format!("{at}/revision"), &admin, json!({ "note": "add a room" })).await.ok();
    let seen = status().await;
    assert_eq!((&seen["status"], &seen["review_note"]), (&json!("revision"), &json!("add a room")));
    assert!(seen.get("notes").is_none(), "the history is for admins: {seen}");
    assert_eq!(site.get(&at, &admin).await.ok()["notes"][0]["notes"], "add a room");

    let sent = send(&site, Method::PUT, &at, &organiser, official(), &[]).await.ok();
    assert_eq!(sent["status"], "pending");
    approve(&site, &admin, &event).await;
    let edited = send(&site, Method::PUT, &at, &organiser, official(), &[]).await.ok();
    assert_eq!(edited["status"], "pending", "an approved official event is read again");

    site.patch(&format!("{at}/decline"), &admin, json!({})).await.refused(400, "reason_required");
    site.patch(&format!("{at}/decline"), &admin, json!({ "reason": "not allowed" })).await.ok();
    assert_eq!(status().await["review_note"], "not allowed");
    send(&site, Method::PUT, &at, &organiser, official(), &[]).await.refused(400, "event_closed");

    // An unofficial one stays open after an edit, until it becomes official.
    let open = format!("/api/events/{}", id(&open));
    let edited = send(&site, Method::PUT, &open, &organiser, Sent::default(), &[]).await.ok();
    assert_eq!(edited["status"], "approved");
    send(&site, Method::PUT, &open, &organiser, official(), &[]).await.refused(400, "document_required");
    let edited = send(&site, Method::PUT, &open, &organiser, official(), &[("document", "p.pdf", PDF)]).await.ok();
    assert_eq!(edited["status"], "pending");
    send(&site, Method::PUT, &open, &admin, official(), &[]).await.refused(403, "not_your_event");
    site.patch("/api/events/00000000-0000-4000-8000-000000000000/decline", &admin, json!({ "reason": "no" }))
        .await
        .refused(404, "event_not_found");
}

#[sqlx::test(migrations = "./migrations")]
async fn only_approved_events_are_open_to_everyone(db: PgPool) {
    let site = Site::new(db).await;
    let (organiser, admin, student, joined) = (
        site.student("organiser").await,
        site.admin("boss").await,
        site.student("student").await,
        site.student("joined").await,
    );
    let event = id(&make(&site, &organiser, Sent::default()).await);
    let at = format!("/api/events/{event}");
    site.post(&format!("{at}/join"), &joined, Value::Null).await.ok();

    for status in ["pending", "revision", "declined", "cancelled", "approved"] {
        site.run(&format!("UPDATE events SET status = '{status}'")).await;
        site.get(&at, &organiser).await.ok();
        site.get(&at, &admin).await.ok();
        let other = site.get(&at, &student).await;
        let posts = site.get(&format!("{at}/threads"), &student).await;
        let member = site.get(&at, &joined).await;
        if status == "approved" {
            other.ok();
            posts.ok();
        } else {
            other.refused(404, "event_not_found");
            posts.refused(404, "event_not_found");
        }
        if matches!(status, "approved" | "cancelled") {
            member.ok();
        } else {
            member.refused(404, "event_not_found");
        }
    }

    // A block closes it, whoever made it.
    let other = site.student("other").await;
    site.block(&student, &organiser).await;
    site.block(&organiser, &other).await;
    for blocked in [&student, &other] {
        site.get(&at, blocked).await.refused(404, "event_not_found");
        assert!(titles(&site.get("/api/events", blocked).await.ok()).is_empty());
    }
}
