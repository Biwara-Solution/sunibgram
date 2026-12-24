use axum::http::Method;
use chrono::{TimeDelta, Utc};
use serde_json::{Value, json};
use sqlx::PgPool;

use crate::site::{Answer, Person, Site, photo, post_id};

const PDF: &[u8] = b"%PDF-1.7 plan";

async fn campus(site: &Site, name: &str) -> String {
    let id: i64 = sqlx::query_scalar("SELECT id FROM faculty_locations WHERE name = $1")
        .bind(name)
        .fetch_one(site.db())
        .await
        .unwrap();
    id.to_string()
}

/// A time this many days from now.
fn day(days: i64) -> String {
    (Utc::now() + TimeDelta::days(days)).to_rfc3339()
}

struct Sent<'a> {
    title: &'a str,
    kind: &'a str,
    campus: &'a str,
    location: &'a str,
    days: (i64, i64),
}

impl Default for Sent<'_> {
    fn default() -> Self {
        Sent { title: "Movie night", kind: "unofficial", campus: "All Regions", location: "Hall", days: (1, 2) }
    }
}

async fn send(
    site: &Site,
    method: Method,
    path: &str,
    who: &Person,
    sent: Sent<'_>,
    files: &[(&str, &str, &[u8])],
) -> Answer {
    let campus = campus(site, sent.campus).await;
    let (start, end) = (day(sent.days.0), day(sent.days.1));
    let fields = [
        ("title", sent.title),
        ("type", sent.kind),
        ("location", sent.location),
        ("start_time", start.as_str()),
        ("end_time", end.as_str()),
        ("faculty_location_ids", campus.as_str()),
    ];
    site.form(method, path, Some(who), &fields, files).await
}

async fn make(site: &Site, who: &Person, sent: Sent<'_>) -> Value {
    let files: &[(&str, &str, &[u8])] = if sent.kind == "official" { &[("document", "plan.pdf", PDF)] } else { &[] };
    send(site, Method::POST, "/api/events", who, sent, files).await.ok()
}

fn id(event: &Value) -> String {
    event["id"].as_str().unwrap().to_owned()
}

fn titles(list: &Value) -> Vec<String> {
    list["data"].as_array().unwrap().iter().map(|event| event["title"].as_str().unwrap().to_owned()).collect()
}

async fn approve(site: &Site, admin: &Person, event: &str) {
    let version = site.get(&format!("/api/events/{event}"), admin).await.ok()["version"].clone();
    site.patch(&format!("/api/events/{event}/approve"), admin, json!({ "version": version })).await.ok();
}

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

#[sqlx::test(migrations = "./migrations")]
async fn lists_filter_and_order_events(db: PgPool) {
    let site = Site::new(db).await;
    let (organiser, viewer, admin) =
        (site.student("organiser").await, site.student("viewer").await, site.admin("boss").await);
    let kemanggisan = campus(&site, "BINUS Kemanggisan").await;
    let senayan = campus(&site, "BINUS Senayan").await;
    let mut made = std::collections::HashMap::new();
    for (title, place, location) in [
        ("later", "All Regions", "Hall"),
        ("soon", "BINUS Kemanggisan", "Room_1"),
        ("running", "BINUS Senayan", "100% fun"),
        ("old", "All Regions", "Roomx1"),
        ("older", "All Regions", "Hall"),
    ] {
        let sent = Sent { title, campus: place, location, ..Sent::default() };
        made.insert(title, id(&make(&site, &organiser, sent).await));
    }
    for (title, start, end) in [("later", 5, 6), ("soon", 1, 2), ("running", -1, 1), ("old", -3, -2), ("older", -9, -8)]
    {
        site.run(&format!(
            "UPDATE events SET start_time = now() + interval '{start} days', end_time = now() + interval '{end} days'
            WHERE title = '{title}'"
        ))
        .await;
    }
    let list = async |query: &str| titles(&site.get(&format!("/api/events{query}"), &viewer).await.ok());

    assert_eq!(list("").await, ["running", "soon", "later", "old", "older"]);
    assert_eq!(list("?when=upcoming").await, ["soon", "later"]);
    assert_eq!(list("?when=now").await, ["running"]);
    assert_eq!(list("?when=past").await, ["old", "older"]);
    site.get("/api/events?when=soon", &viewer).await.refused(400, "invalid_time");
    assert_eq!(list("?q=room_1").await, ["soon"], "_ is a letter");
    assert_eq!(list("?q=%25").await, ["running"], "% is a letter");
    assert_eq!(list(&format!("?campus={kemanggisan}")).await, ["soon", "later", "old", "older"]);
    assert_eq!(list(&format!("?campus={senayan}&when=now")).await, ["running"]);
    let mut pages = Vec::new();
    for page in 1..=3 {
        pages.extend(list(&format!("?limit=2&cursor={page}")).await);
    }
    assert_eq!(pages, ["running", "soon", "later", "old", "older"]);

    site.post(&format!("/api/events/{}/join", made["soon"]), &viewer, Value::Null).await.ok();
    site.post(&format!("/api/events/{}/join", made["later"]), &viewer, Value::Null).await.ok();
    site.run("UPDATE events SET status = 'cancelled' WHERE title = 'soon'").await;
    site.run("UPDATE events SET status = 'pending' WHERE title IN ('old', 'older')").await;
    site.run("UPDATE events SET created_at = now() - interval '1 day' WHERE title = 'older'").await;
    assert_eq!(list("?show=joined").await, ["soon", "later"]);
    assert_eq!(list("").await, ["running", "later"]);
    let mine = titles(&site.get("/api/events?show=mine", &organiser).await.ok());
    assert_eq!(mine, ["running", "later", "old", "older"], "without the cancelled one");
    assert!(list("?show=mine").await.is_empty());
    let own = site.get("/api/events?show=mine&q=later", &organiser).await.ok();
    assert_eq!(own["data"][0]["going_count"], 1);
    let seen = site.get("/api/events?q=later", &viewer).await.ok();
    assert!(seen["data"][0].get("going_count").is_none());

    site.get("/api/events/admin", &viewer).await.refused(403, "admins_only");
    let all = site.get("/api/events/admin", &admin).await.ok();
    assert_eq!(all["meta"]["total"], 5);
    assert_eq!(titles(&all)[..2], ["older", "old"], "what waits is first, the oldest on top");
    let waiting = site.get("/api/events/admin?status=pending&limit=1&page=2", &admin).await.ok();
    assert_eq!((titles(&waiting), &waiting["meta"]["total"]), (vec!["old".to_owned()], &json!(2)));
    assert_eq!(titles(&site.get("/api/events/admin?name=RUNN", &admin).await.ok()), ["running"]);
    assert_eq!(site.get("/api/events/admin?name=organiser", &admin).await.ok()["meta"]["total"], 5);
}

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
    assert_eq!(crate::site::ids(&posts["data"], "id"), [older, newer]);
    assert_eq!(posts["data"][0]["pinned_by_event_admin"], true);
    site.delete(&format!("{at}/threads/{newer}/unpin"), &organiser).await.refused(400, "not_pinned");
    site.delete(&format!("{at}/threads/{older}/unpin"), &organiser).await.ok();
    site.run("UPDATE events SET status = 'pending'").await;
    site.post(&pin(older), &organiser, Value::Null).await.refused(400, "event_not_approved");
}

#[sqlx::test(migrations = "./migrations")]
async fn a_failed_upload_leaves_no_file_and_a_replaced_one_is_queued(db: PgPool) {
    let site = Site::new(db).await;
    let organiser = site.student("organiser").await;
    let picture = photo();
    let official = || Sent { kind: "official", ..Sent::default() };

    let bad_banner: [(&str, &str, &[u8]); 2] = [("document", "plan.pdf", PDF), ("banner", "b.png", b"not a photo")];
    assert!(!send(&site, Method::POST, "/api/events", &organiser, official(), &bad_banner).await.status.is_success());
    let bad_document: [(&str, &str, &[u8]); 2] = [("document", "plan.pdf", b"<html>"), ("banner", "b.png", &picture)];
    send(&site, Method::POST, "/api/events", &organiser, official(), &bad_document).await.refused(400, "document_type");
    let fields = [("title", "x"), ("start_time", "2030-01-01 10:00"), ("end_time", "2030-01-01 11:00")];
    site.form(Method::POST, "/api/events", Some(&organiser), &fields, &[("banner", "b.png", &picture)])
        .await
        .refused(400, "region_required");
    let mut wrong = fields.to_vec();
    wrong.push(("faculty_location_ids", "999999"));
    site.form(Method::POST, "/api/events", Some(&organiser), &wrong, &[("banner", "b.png", &picture)])
        .await
        .refused(400, "invalid_region");
    assert!(site.stored.names().is_empty(), "{:?}", site.stored.names());

    let files: [(&str, &str, &[u8]); 2] = [("document", "../plan.pdf", PDF), ("banner", "b.png", &picture)];
    let event = id(&send(&site, Method::POST, "/api/events", &organiser, official(), &files).await.ok());
    let at = format!("/api/events/{event}");
    assert_eq!(site.get(&at, &organiser).await.ok()["docs"][0]["name"], "plan.pdf");
    let first: (String, String) = sqlx::query_as("SELECT banner_object_name, document_object_name FROM events")
        .fetch_one(site.db())
        .await
        .unwrap();
    send(&site, Method::PUT, &at, &organiser, official(), &files).await.ok();
    let queued: Vec<String> =
        sqlx::query_scalar("SELECT object_name FROM deleted_files ORDER BY 1").fetch_all(site.db()).await.unwrap();
    let mut want = vec![first.0, first.1];
    want.sort();
    assert_eq!(queued, want);
}
