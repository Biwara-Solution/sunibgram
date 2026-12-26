use super::event::{EVENTS, Found, Item, event_not_found, item};
use crate::{
    app::App,
    features::activity::{self, kind::Kind},
    platform::{
        db::{for_viewer, like},
        error::{Result, invalid},
        http::{Json as Body, Me, Page, Path, Query},
        text,
    },
};
use axum::{Json, extract::State};
use chrono::{DateTime, Utc};
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::{Postgres, QueryBuilder};
use uuid::Uuid;

#[derive(Deserialize)]
pub(super) struct AdminWhich {
    #[serde(default)]
    status: String,
    #[serde(default)]
    name: String,
}

/// What waits for an answer comes first, oldest on top.
pub(super) async fn for_admin(
    State(app): State<App>,
    me: Me,
    Query(which): Query<AdminWhich>,
    page: Page,
) -> Result<Json<Value>> {
    let (status, name) = (which.status.trim(), which.name.trim());
    let narrow = |query: &mut QueryBuilder<Postgres>| {
        if !status.is_empty() {
            query.push(" AND events.status = ").push_bind(status.to_owned());
        }
        if !name.is_empty() {
            let pattern = like(name);
            query.push(" AND (events.title ILIKE ").push_bind(pattern.clone());
            query.push(" OR events.user_id IN (SELECT user_id FROM users WHERE user_name ILIKE ");
            query.push_bind(pattern).push("))");
        }
    };
    let mut count = QueryBuilder::new("SELECT count(*) FROM events WHERE true");
    narrow(&mut count);
    let total: i64 = count.build_query_scalar().persistent(false).fetch_one(&app.read).await?;
    let mut query = for_viewer(me.id, EVENTS);
    narrow(&mut query);
    query.push(
        " ORDER BY events.status <> 'pending', CASE WHEN events.status = 'pending' THEN events.created_at END,
            events.created_at DESC, events.id LIMIT ",
    );
    query.push_bind(page.limit).push(" OFFSET ").push_bind(page.offset());
    let found: Vec<Found> = query.build_query_as().persistent(false).fetch_all(&app.read).await?;
    let data: Vec<Item> = found.into_iter().map(|found| item(&app, found, true)).collect();
    Ok(Json(json!({ "data": data, "meta": { "total": total, "page": page.page, "limit": page.limit } })))
}

#[derive(Deserialize)]
pub(super) struct Approval {
    #[serde(default)]
    version: i64,
}

#[derive(Deserialize)]
pub(super) struct Refusal {
    #[serde(default)]
    reason: String,
}

#[derive(Deserialize)]
pub(super) struct Revision {
    #[serde(default)]
    note: String,
}

/// An admin approves only the text that they read.
pub(super) async fn approve(
    State(app): State<App>,
    me: Me,
    Path(id): Path<Uuid>,
    Body(asked): Body<Approval>,
) -> Result<Json<Value>> {
    // A number that is no time matches no event.
    let version = DateTime::from_timestamp_micros(asked.version).unwrap_or_default();
    review(&app, me.id, id, Kind::EventApproved, "approved", "", &["pending"], Some(version)).await
}

pub(super) async fn decline(
    State(app): State<App>,
    me: Me,
    Path(id): Path<Uuid>,
    Body(asked): Body<Refusal>,
) -> Result<Json<Value>> {
    let reason = asked.reason.trim();
    if reason.is_empty() {
        return Err(invalid("reason_required", "reason is required"));
    }
    review(&app, me.id, id, Kind::EventDeclined, "declined", reason, &["pending"], None).await
}

pub(super) async fn ask_revision(
    State(app): State<App>,
    me: Me,
    Path(id): Path<Uuid>,
    Body(asked): Body<Revision>,
) -> Result<Json<Value>> {
    let note = asked.note.trim();
    if note.is_empty() {
        return Err(invalid("note_required", "note is required"));
    }
    review(&app, me.id, id, Kind::EventRevision, "revision", note, &["pending", "approved"], None).await
}

#[allow(clippy::too_many_arguments)]
async fn review(
    app: &App,
    admin: i64,
    id: Uuid,
    notice: Kind,
    status: &str,
    note: &str,
    from: &[&str],
    version: Option<DateTime<Utc>>,
) -> Result<Json<Value>> {
    if text::length(note) > 1000 {
        return Err(invalid("note_too_long", "note must be 1000 characters or less"));
    }
    let from: Vec<String> = from.iter().map(|status| (*status).to_owned()).collect();
    let mut change = app.write.begin().await?;
    // One statement, so the organiser cannot change the text between the check and the answer.
    let answered = sqlx::query!(
        "WITH changed AS (
            UPDATE events SET status = $2, updated_at = now()
            WHERE id = $1 AND status = ANY($3) AND ($4::timestamptz IS NULL OR updated_at = $4)
            RETURNING id
        )
        INSERT INTO event_reviews (event_id, admin_id, action, note) SELECT id, $5, $2, $6 FROM changed",
        id,
        status,
        &from,
        version,
        admin,
        note
    )
    .execute(&mut *change)
    .await?;
    if answered.rows_affected() == 0 {
        let now = sqlx::query_scalar!("SELECT updated_at FROM events WHERE id = $1", id)
            .fetch_optional(&app.write)
            .await?
            .ok_or_else(event_not_found)?;
        return Err(if version.is_some_and(|version| version != now) {
            invalid("event_changed", "the organiser changed this event, open it again")
        } else {
            invalid("event_answered", "event is not waiting for this answer any more")
        });
    }
    let notices = activity::save_about_event(&mut change, notice, id).await?;
    change.commit().await?;
    notices.announce(app).await;
    Ok(Json(json!({ "message": "event reviewed successfully" })))
}
