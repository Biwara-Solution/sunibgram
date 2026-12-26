use super::{kind::Kind, read_notices::read_at};
use crate::{
    app::App,
    features::{people::privacy::wants, posts::visible},
    platform::{
        db::{cursor, read_cursor},
        error::{Result, invalid},
        http::{Cursor, Me, Query},
        text,
    },
};
use axum::{Json, extract::State};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::AssertSqlSafe;
use std::sync::LazyLock;
use uuid::Uuid;

/// The rows of the reader $1 that still make sense. The actor of a like or repost is the newest person who
/// still likes or reposts the post, so an undone like is never shown. OFFSET 0 makes Postgres look up one
/// row at a time. Without it, it reads all followers of the reader and all photos of the app first.
pub(super) static ITEMS: LazyLock<String> = LazyLock::new(|| {
    format!(
        "FROM notifications n
        JOIN user_settings mine ON mine.user_id = $1
        JOIN users actor ON actor.user_id = CASE n.type
            WHEN 'like' THEN (SELECT l.user_id FROM likes l
                WHERE l.thread_id = n.reference_id AND l.user_id <> $1 AND {wants_like}
                ORDER BY l.created_at DESC LIMIT 1)
            WHEN 'repost' THEN (SELECT p.user_id FROM threads p
                WHERE p.original_thread_id = n.reference_id AND p.type = 'REPOST' AND p.user_id <> $1 AND {wants_repost}
                ORDER BY p.created_at DESC LIMIT 1)
            ELSE n.sender_user_id END
        LEFT JOIN LATERAL (
            SELECT threads.thread_id, threads.content, threads.like_count, threads.repost_count FROM threads
            WHERE threads.thread_id = n.reference_id AND {visible}
        ) post ON n.type IN ('like', 'repost', 'comment', 'mention', 'quote')
        LEFT JOIN community_events event
            ON n.type IN ('community_event_invite', 'community_event_mention') AND event.id = n.reference_id
        LEFT JOIN communities community
            ON n.type IN ('community_request', 'community_accepted') AND community.community_id = n.reference_id
        LEFT JOIN events campus ON campus.id = n.event_id
        LEFT JOIN reports removed ON removed.id = n.report_id
        LEFT JOIN violations reason ON reason.id = removed.violation_id
        WHERE n.recipient_user_id = $1 AND (n.event_id IS NOT NULL OR {wants_actor}) AND CASE n.type
            WHEN 'event_reminder' THEN campus.status = 'approved'
                AND EXISTS (SELECT 1 FROM event_participants p WHERE p.event_id = n.event_id AND p.user_id = $1)
            WHEN 'event_cancelled' THEN campus.status = 'cancelled'
            WHEN 'event_approved' THEN campus.status = 'approved'
            WHEN 'event_revision' THEN campus.status = 'revision'
            WHEN 'event_declined' THEN campus.status = 'declined'
            WHEN 'follow' THEN EXISTS (SELECT 1 FROM follows f
                WHERE f.follower_id = n.sender_user_id AND f.following_id = $1 OFFSET 0)
            WHEN 'follow_request' THEN EXISTS (SELECT 1 FROM follow_requests f
                WHERE f.requester_id = n.sender_user_id AND f.target_id = $1)
            WHEN 'community_request' THEN EXISTS (SELECT 1 FROM community_requests q
                    WHERE q.community_id = n.reference_id AND q.user_id = n.sender_user_id AND q.status = 'PENDING')
                AND EXISTS (SELECT 1 FROM community_members cm
                    WHERE cm.community_id = n.reference_id AND cm.user_id = $1 AND cm.role = 'ADMIN')
            WHEN 'follow_accepted' THEN true
            WHEN 'post_removed' THEN true
            WHEN 'like' THEN post.thread_id IS NOT NULL AND mine.like_notices
            ELSE COALESCE(post.thread_id, event.id, community.community_id) IS NOT NULL END",
        wants_like = wants("$1", "l.user_id"),
        wants_repost = wants("$1", "p.user_id"),
        wants_actor = wants("$1", "actor.user_id"),
        visible = *visible::VISIBLE,
    )
});

#[derive(sqlx::FromRow)]
struct Found {
    id: i64,
    r#type: String,
    reference_id: Option<i64>,
    created_at: DateTime<Utc>,
    is_new: bool,
    actor_id: i64,
    actor_name: String,
    actor_avatar: String,
    actor_private: bool,
    is_following: bool,
    others: i64,
    text: Option<String>,
    has_media: bool,
    title: Option<String>,
    event_id: Option<Uuid>,
    event_start: Option<DateTime<Utc>>,
}

#[derive(Serialize)]
pub(super) struct Actor {
    user_id: i64,
    username: String,
    avatar_url: String,
    is_private: bool,
    is_following: bool,
}

#[derive(Serialize)]
pub(super) struct Item {
    pub(super) id: i64,
    r#type: String,
    pub(super) reference_id: i64,
    pub(super) created_at: String,
    pub(super) is_new: bool,
    pub(super) actor: Actor,
    /// How many more people did the same.
    pub(super) others: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) text: Option<String>,
    pub(super) has_media: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) event_id: Option<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) event_start: Option<String>,
}

#[derive(Serialize)]
pub(super) struct List {
    data: Vec<Item>,
    meta: ListMeta,
}

#[derive(Serialize)]
struct ListMeta {
    #[serde(skip_serializing_if = "Option::is_none")]
    next_cursor: Option<String>,
    /// When the reader last read Activity, in microseconds. The app sends it back for the rest of the visit,
    /// because opening Activity marks it read and the rows must keep their mark.
    new_since: i64,
}

#[derive(Deserialize)]
pub(super) struct Which {
    #[serde(default)]
    filter: String,
    new_since: Option<i64>,
}

/// The kinds that a filter of Activity shows. None shows all.
fn kinds(filter: &str) -> Result<Option<Vec<&'static str>>> {
    let kinds: &[Kind] = match filter {
        "" => return Ok(None),
        "follows" => &[Kind::Follow, Kind::FollowRequest, Kind::FollowAccepted],
        "replies" => &[Kind::Comment],
        "mentions" => &[Kind::Mention, Kind::CommunityEventMention],
        "quotes" => &[Kind::Quote],
        "reposts" => &[Kind::Repost],
        "communities" => &[
            Kind::CommunityRequest,
            Kind::CommunityAccepted,
            Kind::CommunityEventInvite,
            Kind::EventReminder,
            Kind::EventCancelled,
            Kind::EventApproved,
            Kind::EventRevision,
            Kind::EventDeclined,
        ],
        _ => return Err(invalid("bad_request", "unknown filter")),
    };
    Ok(Some(kinds.iter().map(|kind| kind.name()).collect()))
}

pub(super) async fn list(
    State(app): State<App>,
    me: Me,
    Query(which): Query<Which>,
    Query(at): Query<Cursor>,
) -> Result<Json<List>> {
    static LIST: LazyLock<String> = LazyLock::new(|| {
        format!(
            "SELECT n.id, n.type, n.reference_id, n.created_at, n.created_at > $2 AS is_new, actor.user_id AS actor_id,
                CASE WHEN actor.delete_after IS NULL THEN actor.user_name ELSE '' END AS actor_name,
                COALESCE((SELECT p.avatar_object_name FROM user_profiles p
                    WHERE p.user_id = actor.user_id AND actor.delete_after IS NULL), '') AS actor_avatar,
                actor.is_private AS actor_private,
                EXISTS (SELECT 1 FROM follows f WHERE f.follower_id = $1 AND f.following_id = actor.user_id OFFSET 0)
                    AS is_following,
                GREATEST(0, CASE n.type
                    WHEN 'like' THEN post.like_count - 1
                        - (SELECT count(*) FROM likes l WHERE l.thread_id = n.reference_id AND l.user_id = $1)
                    WHEN 'repost' THEN post.repost_count - 1 - (SELECT count(*) FROM threads p
                        WHERE p.original_thread_id = n.reference_id AND p.type = 'REPOST' AND p.user_id = $1)
                    ELSE 0 END) AS others,
                COALESCE(post.content, removed.post_text) AS text,
                post.thread_id IS NOT NULL
                    AND EXISTS (SELECT 1 FROM thread_media m WHERE m.thread_id = post.thread_id OFFSET 0) AS has_media,
                COALESCE(event.title, community.name, campus.title, reason.name) AS title,
                n.event_id, campus.start_time AS event_start
            {} AND ($3::text[] IS NULL OR n.type = ANY($3))
                AND ($4::timestamptz IS NULL OR (n.created_at, n.id) < ($4, $5))
            ORDER BY n.created_at DESC, n.id DESC LIMIT $6",
            *ITEMS
        )
    });
    let kinds = kinds(&which.filter)?;
    let after = if at.is_first() { None } else { Some(read_cursor(at.at())?) };
    let since = match which.new_since.and_then(DateTime::from_timestamp_micros) {
        Some(since) => since,
        None => read_at(&app, me.id).await?,
    };
    let mut found: Vec<Found> = sqlx::query_as(AssertSqlSafe(LIST.as_str()))
        .bind(me.id)
        .bind(since)
        .bind(kinds)
        .bind(after.map(|(time, _)| time))
        .bind(after.map_or(0, |(_, id)| id))
        .bind(at.limit() as i64 + 1)
        .fetch_all(&app.read)
        .await?;
    let more = found.len() > at.limit();
    found.truncate(at.limit());
    let next_cursor = found.last().filter(|_| more).map(|last| cursor(last.created_at, last.id));
    let data = found.into_iter().map(|row| Item {
        id: row.id,
        r#type: row.r#type,
        reference_id: row.reference_id.unwrap_or(0),
        created_at: text::time(row.created_at),
        is_new: row.is_new,
        actor: Actor {
            user_id: row.actor_id,
            username: row.actor_name,
            avatar_url: app.files.url(&row.actor_avatar),
            is_private: row.actor_private,
            is_following: row.is_following,
        },
        others: row.others,
        text: row.text.filter(|text| !text.is_empty()),
        has_media: row.has_media,
        title: row.title,
        event_id: row.event_id,
        event_start: row.event_start.map(text::event_time),
    });
    Ok(Json(List { data: data.collect(), meta: ListMeta { next_cursor, new_since: since.timestamp_micros() } }))
}
