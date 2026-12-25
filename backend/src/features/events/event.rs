use crate::{
    app::App,
    features::explore::words::unblocked,
    platform::{
        db::for_viewer,
        error::{Error, Result, not_found},
        text,
    },
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::{PgPool, Postgres, QueryBuilder};
use uuid::Uuid;

pub(super) fn event_not_found() -> Error {
    not_found("event_not_found", "event not found")
}

#[derive(Serialize, Deserialize)]
pub(super) struct Campus {
    id: i64,
    name: String,
    region: String,
    is_all_regions: bool,
}

/// An event as one person sees it.
#[derive(sqlx::FromRow)]
pub(super) struct Found {
    pub(super) id: Uuid,
    pub(super) user_id: i64,
    pub(super) title: String,
    pub(super) description: String,
    pub(super) location: String,
    r#type: String,
    pub(super) status: String,
    pub(super) start_time: DateTime<Utc>,
    pub(super) end_time: DateTime<Utc>,
    pub(super) banner_object_name: String,
    pub(super) document_object_name: String,
    pub(super) document_name: String,
    pub(super) participant_count: i32,
    pub(super) updated_at: DateTime<Utc>,
    pub(super) organiser: String,
    pub(super) joined: bool,
    /// Only for the organiser: what an admin wrote last.
    pub(super) review_note: Option<String>,
    pub(super) audience: sqlx::types::Json<Vec<Campus>>,
}

/// `$1` is the viewer.
pub(super) const EVENTS: &str = "SELECT events.id, events.user_id, events.title, events.description, events.location,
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
pub(super) fn open_to_viewer(query: &mut QueryBuilder<Postgres>) {
    query.push(format!(
        " AND {} AND (organiser.delete_after IS NULL OR events.status = 'cancelled')",
        unblocked("events.user_id")
    ));
}

/// One event, when this person may open it. Admins open every event.
pub(super) async fn find(db: &PgPool, viewer: i64, admin: bool, id: Uuid) -> Result<Found> {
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

#[derive(Serialize)]
pub(super) struct Organiser {
    user_id: i64,
    username: String,
}

#[derive(Serialize)]
pub(super) struct Item {
    pub(super) id: Uuid,
    pub(super) title: String,
    pub(super) description: String,
    pub(super) location: String,
    r#type: String,
    pub(super) status: String,
    pub(super) start_time: String,
    pub(super) end_time: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub(super) banner_url: String,
    pub(super) audience: Vec<Campus>,
    pub(super) organiser: Organiser,
    pub(super) is_joined: bool,
    /// Only for the organiser and the admin list.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) going_count: Option<i32>,
    /// Changes with every edit. An admin sends back the one they read.
    pub(super) version: i64,
}

pub(super) fn item(app: &App, found: Found, counts: bool) -> Item {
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
