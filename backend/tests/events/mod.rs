mod cancel_event;
mod join;
mod list_events;
mod pin_post;
mod review_event;
mod update_event;

use crate::support::{Answer, Person, Site, photo, post_id};
use axum::http::Method;
use chrono::{TimeDelta, Utc};
use serde_json::{Value, json};
use sqlx::PgPool;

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
