mod add_comment;
mod invite;
mod list_events;
mod react;
mod show_event;

use crate::support::{Answer, Person, Site, ids, photo};
use axum::http::Method;
use serde_json::{Value, json};
use sqlx::PgPool;

/// The form of an event. Times are "2030-01-01 10:00".
async fn send_event(
    site: &Site,
    method: Method,
    path: &str,
    who: &Person,
    (start, end): (&str, &str),
    invited: Option<&[i64]>,
    files: &[(&str, &str, &[u8])],
) -> Answer {
    let invited: Option<Vec<String>> = invited.map(|ids| ids.iter().map(i64::to_string).collect());
    let mut fields = vec![("title", "Meeting"), ("start_time", start), ("end_time", end)];
    if let Some(invited) = &invited {
        if invited.is_empty() {
            fields.push(("invitee_user_ids", ""));
        }
        fields.extend(invited.iter().map(|id| ("invitee_user_ids", id.as_str())));
    }
    site.form(method, path, Some(who), &fields, files).await
}

const LATER: (&str, &str) = ("2030-01-01 10:00", "2030-01-01 11:00");

async fn make(site: &Site, community: i64, admin: &Person, invited: &[i64]) -> i64 {
    let path = format!("/api/communities/{community}/community-events");
    let made = send_event(site, Method::POST, &path, admin, LATER, Some(invited), &[]).await.ok();
    made["id"].as_i64().unwrap()
}

async fn comment(site: &Site, event: i64, who: &Person, content: &str) -> Answer {
    site.post(&format!("/api/community-events/{event}/comments"), who, json!({ "content": content })).await
}

async fn listed(site: &Site, community: i64, who: &Person) -> Vec<i64> {
    let list = site.get(&format!("/api/communities/{community}/community-events"), who).await.ok();
    ids(&list["data"], "id")
}

/// Who got a notice of this type about this event, after the work that follows an answer.
async fn told(site: &Site, kind: &str, event: i64) -> Vec<i64> {
    site.settled().await;
    sqlx::query_scalar("SELECT recipient_user_id FROM notifications WHERE type = $1 AND reference_id = $2 ORDER BY 1")
        .bind(kind)
        .bind(event)
        .fetch_all(site.db())
        .await
        .unwrap()
}

/// Such a person may not open the event, comment on it, or react to it.
async fn refused_everything(site: &Site, event: i64, who: &Person) {
    let at = format!("/api/community-events/{event}");
    site.get(&at, who).await.refused(403, "event_hidden");
    site.get(&format!("{at}/comments"), who).await.refused(403, "event_hidden");
    comment(site, event, who, "hello").await.refused(403, "event_hidden");
    site.put(&format!("{at}/reaction"), who, json!({ "emoji": "👍" })).await.refused(403, "event_hidden");
}
