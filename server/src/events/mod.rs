//! Campus events: the lists and one event, their posts and pin, and who goes.

use axum::{
    Json, Router,
    extract::State,
    middleware::from_fn_with_state,
    routing::{delete, get, patch, post},
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::{PgPool, Postgres, QueryBuilder};
use uuid::Uuid;

use crate::{
    app::App,
    core::{
        db::{for_viewer, like},
        error::{Error, Result, forbidden, invalid, not_found},
        http::{Cursor, Me, Page, Path, Query, admins_only},
        text,
    },
    explore::unblocked,
    people::blocks::{NextPage, PageCursor},
    posts::{POST, list, post_not_found, view},
};

mod write;

pub fn routes(app: &App) -> Router<App> {
    let admin = Router::new()
        .route("/events/admin", get(for_admin))
        .route("/events/{id}/approve", patch(write::approve))
        .route("/events/{id}/decline", patch(write::decline))
        .route("/events/{id}/revision", patch(write::ask_revision))
        .route_layer(from_fn_with_state(app.clone(), admins_only));
    Router::new()
        .route("/events", get(all).post(write::create))
        .route("/events/{id}", get(one).put(write::update).delete(write::remove))
        .route("/events/{id}/threads", get(posts))
        .route("/events/{id}/threads/{thread_id}/pin", post(pin))
        .route("/events/{id}/threads/{thread_id}/unpin", delete(unpin))
        .route("/events/{id}/join", post(join))
        .route("/events/{id}/leave", delete(leave))
        .merge(admin)
}

fn event_not_found() -> Error {
    not_found("event_not_found", "event not found")
}

#[derive(Serialize, Deserialize)]
struct Campus {
    id: i64,
    name: String,
    region: String,
    is_all_regions: bool,
}

/// An event as one person sees it.
#[derive(sqlx::FromRow)]
struct Found {
    id: Uuid,
    user_id: i64,
    title: String,
    description: String,
    location: String,
    r#type: String,
    status: String,
    start_time: DateTime<Utc>,
    end_time: DateTime<Utc>,
    banner_object_name: String,
    document_object_name: String,
    document_name: String,
    participant_count: i32,
    updated_at: DateTime<Utc>,
    organiser: String,
    joined: bool,
    /// Only for the organiser: what an admin wrote last.
    review_note: Option<String>,
    audience: sqlx::types::Json<Vec<Campus>>,
}

/// `$1` is the viewer.
const EVENTS: &str = "SELECT events.id, events.user_id, events.title, events.description, events.location,
    events.type, events.status, events.start_time, events.end_time, events.banner_object_name,
    events.document_object_name, events.document_name, events.participant_count, events.updated_at,
    CASE WHEN organiser.delete_after IS NULL THEN organiser.user_name ELSE '' END AS organiser,
    mine.user_id IS NOT NULL AS joined,
    CASE WHEN events.user_id = $1 AND events.status IN ('revision', 'declined') THEN (
        SELECT v.note FROM event_reviews v WHERE v.event_id = events.id ORDER BY v.created_at DESC LIMIT 1) END
        AS review_note,
    (SELECT COALESCE(json_agg(json_build_object('id', c.id, 'name', c.name, 'region', c.region,
            'is_all_regions', c.is_all_regions) ORDER BY c.sort_order, c.region, c.name), '[]')
        FROM event_faculty_locations a JOIN faculty_locations c ON c.id = a.faculty_location_id
        WHERE a.event_id = events.id) AS audience
    FROM events
    JOIN users organiser ON organiser.user_id = events.user_id
    LEFT JOIN event_participants mine ON mine.event_id = events.id AND mine.user_id = $1
    WHERE true";

/// Also hides the events of someone who leaves, but not the word that one is cancelled.
fn open_to_viewer(query: &mut QueryBuilder<Postgres>) {
    query.push(format!(
        " AND {} AND (organiser.delete_after IS NULL OR events.status = 'cancelled')",
        unblocked("events.user_id")
    ));
}

/// One event, when this person may open it. Admins open every event.
async fn find(db: &PgPool, viewer: i64, admin: bool, id: Uuid) -> Result<Found> {
    let mut query = for_viewer(viewer, EVENTS);
    query.push(" AND events.id = ").push_bind(id);
    if !admin {
        open_to_viewer(&mut query);
        query.push(
            " AND (events.status = 'approved' OR events.user_id = $1
                OR events.status = 'cancelled' AND mine.user_id IS NOT NULL)",
        );
    }
    query.build_query_as().fetch_optional(db).await?.ok_or_else(event_not_found)
}

// Answers ---------------------------------------------------------------------------------------

#[derive(Serialize)]
struct Organiser {
    user_id: i64,
    username: String,
}

#[derive(Serialize)]
struct Item {
    id: Uuid,
    title: String,
    description: String,
    location: String,
    r#type: String,
    status: String,
    start_time: String,
    end_time: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    banner_url: String,
    audience: Vec<Campus>,
    organiser: Organiser,
    is_joined: bool,
    /// Only for the organiser and the admin list.
    #[serde(skip_serializing_if = "Option::is_none")]
    going_count: Option<i32>,
    /// Changes with every edit. An admin sends back the one they read.
    version: i64,
}

fn item(app: &App, found: Found, counts: bool) -> Item {
    Item {
        id: found.id,
        title: found.title,
        description: found.description,
        location: found.location,
        r#type: found.r#type,
        status: found.status,
        start_time: text::event_time(found.start_time),
        end_time: text::event_time(found.end_time),
        banner_url: app.files.url(&found.banner_object_name),
        audience: found.audience.0,
        organiser: Organiser { user_id: found.user_id, username: found.organiser },
        is_joined: found.joined,
        going_count: counts.then_some(found.participant_count),
        version: found.updated_at.timestamp_micros(),
    }
}

#[derive(Serialize)]
struct Document {
    name: String,
    url: String,
}

#[derive(Serialize)]
struct Note {
    revision_number: i64,
    notes: String,
    admin_name: String,
    created_at: String,
}

#[derive(Serialize)]
struct Detail {
    #[serde(flatten)]
    item: Item,
    docs: Vec<Document>,
    #[serde(skip_serializing_if = "Option::is_none")]
    review_note: Option<String>,
    /// Only for admins.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    notes: Vec<Note>,
}

async fn one(State(app): State<App>, me: Me, Path(id): Path<Uuid>) -> Result<Json<Detail>> {
    let mut found = find(&app.read, me.id, me.is_admin(), id).await?;
    let mut docs = Vec::new();
    if !found.document_object_name.is_empty() {
        docs.push(Document {
            url: app.files.link(&found.document_object_name).await?,
            name: std::mem::take(&mut found.document_name),
        });
    }
    let notes = if me.is_admin() { notes(&app, id).await? } else { Vec::new() };
    let review_note = found.review_note.take().filter(|note| !note.is_empty());
    let counts = found.user_id == me.id;
    Ok(Json(Detail { item: item(&app, found, counts), docs, review_note, notes }))
}

async fn notes(app: &App, event: Uuid) -> Result<Vec<Note>> {
    let rows = sqlx::query!(
        r#"SELECT v.note, COALESCE(u.name, '') AS "admin!", v.created_at
        FROM event_reviews v LEFT JOIN users u ON u.user_id = v.admin_id
        WHERE v.event_id = $1 AND v.action IN ('declined', 'revision')
        ORDER BY v.created_at"#,
        event
    )
    .fetch_all(&app.read)
    .await?;
    Ok(rows
        .into_iter()
        .zip(1..)
        .map(|(row, revision_number)| Note {
            revision_number,
            notes: row.note,
            admin_name: row.admin,
            created_at: text::time(row.created_at),
        })
        .collect())
}

// Lists -----------------------------------------------------------------------------------------

#[derive(Deserialize)]
struct Which {
    #[serde(default)]
    when: String,
    #[serde(default)]
    q: String,
    campus: Option<String>,
    #[serde(default)]
    show: String,
}

#[derive(Serialize)]
struct Events {
    data: Vec<Item>,
    meta: NextPage,
}

/// What `when` adds to the list, and its order. Without one, what is not over comes first, soonest on top,
/// then what is over, newest on top.
fn when(when: &str) -> Result<(&'static str, &'static str)> {
    Ok(match when {
        "upcoming" => (" AND events.start_time > now()", "events.start_time, events.id"),
        "now" => (" AND events.start_time <= now() AND events.end_time >= now()", "events.start_time, events.id"),
        "past" => (" AND events.end_time < now()", "events.end_time DESC, events.id"),
        "" => (
            "",
            "events.end_time < now(), CASE WHEN events.end_time < now()
                THEN -extract(epoch FROM events.start_time) ELSE extract(epoch FROM events.start_time) END, events.id",
        ),
        _ => return Err(invalid("invalid_time", "invalid time: use upcoming, now or past")),
    })
}

/// Every list outside the admin pages: the calendar, search, my events and the events I go to.
async fn all(
    State(app): State<App>,
    me: Me,
    Query(which): Query<Which>,
    Query(at): Query<PageCursor>,
) -> Result<Json<Events>> {
    let (time, order) = when(&which.when)?;
    let mut query = for_viewer(me.id, EVENTS);
    match which.show.as_str() {
        "mine" => {
            query.push(" AND events.user_id = $1 AND events.status <> 'cancelled'");
        }
        "joined" => {
            open_to_viewer(&mut query);
            query.push(" AND mine.user_id IS NOT NULL AND events.status IN ('approved', 'cancelled')");
        }
        _ => {
            open_to_viewer(&mut query);
            query.push(" AND events.status = 'approved'");
        }
    }
    query.push(time);
    let words = which.q.trim();
    if !words.is_empty() {
        let pattern = like(words);
        query.push(" AND (events.title ILIKE ").push_bind(pattern.clone());
        query.push(" OR events.location ILIKE ").push_bind(pattern.clone());
        query.push(" OR events.description ILIKE ").push_bind(pattern).push(")");
    }
    let campus = which.campus.and_then(|campus| campus.parse::<i64>().ok()).filter(|campus| *campus > 0);
    if let Some(campus) = campus {
        query.push(
            " AND EXISTS (SELECT 1 FROM event_faculty_locations a
                JOIN faculty_locations c ON c.id = a.faculty_location_id
                WHERE a.event_id = events.id AND (c.is_all_regions OR c.id = ",
        );
        query.push_bind(campus).push("))");
    }
    query.push(format!(" ORDER BY {order} LIMIT "));
    query.push_bind(at.limit()).push(" OFFSET ").push_bind(at.offset());
    let found: Vec<Found> = query.build_query_as().persistent(words.is_empty()).fetch_all(&app.read).await?;
    let meta = at.next(found.len());
    let data = found.into_iter().map(|found| {
        let counts = found.user_id == me.id;
        item(&app, found, counts)
    });
    Ok(Json(Events { data: data.collect(), meta }))
}

#[derive(Deserialize)]
struct AdminWhich {
    #[serde(default)]
    status: String,
    #[serde(default)]
    name: String,
}

/// What waits for an answer comes first, oldest on top.
async fn for_admin(State(app): State<App>, me: Me, Query(which): Query<AdminWhich>, page: Page) -> Result<Json<Value>> {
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

// Posts of an event -----------------------------------------------------------------------------

#[derive(Deserialize)]
struct PostSort {
    #[serde(default)]
    sort: String,
}

/// The posts of an event. The one that the organiser pinned is on top.
async fn posts(
    State(app): State<App>,
    me: Me,
    Path(id): Path<Uuid>,
    Query(asked): Query<PostSort>,
    Query(at): Query<Cursor>,
) -> Result<Json<view::Answer>> {
    find(&app.read, me.id, false, id).await?;
    let sort = match asked.sort.as_str() {
        "" | "latest" => list::Sort::Recent,
        "top" => list::Sort::Top,
        _ => return Err(invalid("invalid_sort", "invalid sort: use latest or top")),
    };
    let filter = list::Filter { event: Some(id), kinds: vec![POST], sort, ..list::Filter::default() };
    let mut page = list::list(&app, me.id, filter, at.at(), at.limit()).await?;
    let pinned = sqlx::query_scalar!("SELECT pinned_thread_id FROM events WHERE id = $1", id)
        .fetch_optional(&app.read)
        .await?
        .flatten();
    let shows_pin = view::pin_first(&app, me.id, &mut page, pinned, at.is_first()).await;
    let mut answer = view::page(&app, me.id, page).await?;
    if shows_pin {
        answer.data[0].pinned_by_event_admin = Some(true);
    }
    Ok(Json(answer))
}

/// The pinned post of an event, after checking that the viewer is the organiser of an approved one.
async fn own_pin(app: &App, me: i64, id: Uuid) -> Result<Option<i64>> {
    let event = sqlx::query!("SELECT user_id, status, pinned_thread_id FROM events WHERE id = $1", id)
        .fetch_optional(&app.write)
        .await?
        .ok_or_else(event_not_found)?;
    if event.status != "approved" {
        return Err(invalid("event_not_approved", "event is not approved"));
    }
    if event.user_id != me {
        return Err(forbidden("not_your_event", "forbidden"));
    }
    Ok(event.pinned_thread_id)
}

/// Takes the place of the post that was pinned before.
async fn pin(State(app): State<App>, me: Me, Path((id, thread)): Path<(Uuid, i64)>) -> Result<Json<Value>> {
    let pinned = own_pin(&app, me.id, id).await?;
    // A reply to a post of the event, and a repost of one, belong to it too.
    let belongs = sqlx::query_scalar!(
        r#"SELECT EXISTS (SELECT 1 FROM threads tagged WHERE tagged.event_id = $2 AND tagged.thread_id IN (
            t.thread_id, CASE WHEN t.type = 'REPOST' THEN t.original_thread_id END, t.root_id, t.parent_id)) AS "belongs!"
        FROM threads t WHERE t.thread_id = $1"#,
        thread,
        id
    )
    .fetch_optional(&app.write)
    .await?
    .ok_or_else(post_not_found)?;
    if !belongs {
        return Err(invalid("not_in_event", "thread does not belong to this event"));
    }
    if pinned == Some(thread) {
        return Err(invalid("already_pinned", "already pinned"));
    }
    // updated_at stays: it is the version that an admin approves.
    sqlx::query!("UPDATE events SET pinned_thread_id = $2 WHERE id = $1", id, thread).execute(&app.write).await?;
    Ok(Json(json!({ "message": "event thread pinned successfully" })))
}

async fn unpin(State(app): State<App>, me: Me, Path((id, thread)): Path<(Uuid, i64)>) -> Result<Json<Value>> {
    own_pin(&app, me.id, id).await?;
    let gone =
        sqlx::query!("UPDATE events SET pinned_thread_id = NULL WHERE id = $1 AND pinned_thread_id = $2", id, thread)
            .execute(&app.write)
            .await?;
    if gone.rows_affected() == 0 {
        return Err(invalid("not_pinned", "not pinned"));
    }
    Ok(Json(json!({ "message": "event thread unpinned successfully" })))
}

// Going -----------------------------------------------------------------------------------------

async fn join(State(app): State<App>, me: Me, Path(id): Path<Uuid>) -> Result<Json<Value>> {
    let event = find(&app.write, me.id, false, id).await?;
    if event.status != "approved" {
        return Err(invalid("event_not_open", "event is not open"));
    }
    if event.end_time < Utc::now() {
        return Err(invalid("event_over", "event has already ended"));
    }
    // One statement, so the count moves only with a row that was really made. The event is asked again in it,
    // because it can be cancelled in between.
    sqlx::query!(
        "WITH made AS (
            INSERT INTO event_participants (user_id, event_id)
            SELECT $1, id FROM events WHERE id = $2 AND status = 'approved' FOR NO KEY UPDATE
            ON CONFLICT DO NOTHING RETURNING event_id
        )
        UPDATE events SET participant_count = participant_count + 1 WHERE id IN (SELECT event_id FROM made)",
        me.id,
        id
    )
    .execute(&app.write)
    .await?;
    Ok(Json(json!({ "message": "joined event successfully" })))
}

async fn leave(State(app): State<App>, me: Me, Path(id): Path<Uuid>) -> Result<Json<Value>> {
    sqlx::query!(
        "WITH gone AS (DELETE FROM event_participants WHERE user_id = $1 AND event_id = $2 RETURNING event_id)
        UPDATE events SET participant_count = GREATEST(participant_count - 1, 0)
        WHERE id IN (SELECT event_id FROM gone)",
        me.id,
        id
    )
    .execute(&app.write)
    .await?;
    Ok(Json(json!({ "message": "left event successfully" })))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_list_knows_three_times() {
        assert!(when("past").unwrap().1.starts_with("events.end_time DESC"));
        assert_eq!(when("").unwrap().0, "");
        assert_eq!(when("soon").unwrap_err().code, "invalid_time");
    }
}
