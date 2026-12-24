//! Notices: what happened, for the Activity page.

use std::{sync::LazyLock, time::Duration};

use axum::{
    Json, Router,
    extract::State,
    routing::{delete, get, post},
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::AssertSqlSafe;
use tokio::sync::Semaphore;
use uuid::Uuid;

use crate::{
    app::App,
    core::{
        db::{cursor, read_cursor},
        error::{Result, invalid, not_found},
        http::{Cursor, Me, Path, Query},
        text,
    },
    people::wants,
    posts::visible,
};

const NEW_MOST: i64 = 100;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Like,
    Repost,
    Comment,
    Mention,
    Quote,
    Follow,
    FollowRequest,
    FollowAccepted,
    CommunityRequest,
    CommunityAccepted,
    CommunityEventInvite,
    CommunityEventMention,
    EventReminder,
    EventCancelled,
    EventApproved,
    EventRevision,
    EventDeclined,
    PostRemoved,
}

impl Kind {
    /// The name in the database and in the app.
    pub fn name(self) -> &'static str {
        match self {
            Kind::Like => "like",
            Kind::Repost => "repost",
            Kind::Comment => "comment",
            Kind::Mention => "mention",
            Kind::Quote => "quote",
            Kind::Follow => "follow",
            Kind::FollowRequest => "follow_request",
            Kind::FollowAccepted => "follow_accepted",
            Kind::CommunityRequest => "community_request",
            Kind::CommunityAccepted => "community_accepted",
            Kind::CommunityEventInvite => "community_event_invite",
            Kind::CommunityEventMention => "community_event_mention",
            Kind::EventReminder => "event_reminder",
            Kind::EventCancelled => "event_cancelled",
            Kind::EventApproved => "event_approved",
            Kind::EventRevision => "event_revision",
            Kind::EventDeclined => "event_declined",
            Kind::PostRemoved => "post_removed",
        }
    }
}

pub fn routes() -> Router<App> {
    Router::new()
        .route("/notifications", get(list))
        .route("/notifications/new-count", get(count_new))
        .route("/notifications/read", post(mark_read))
        .route("/notifications/{id}", delete(remove))
}

// Telling people --------------------------------------------------------------------------------

/// At most this many notices are written at once. The rest wait, so a busy post never takes the database
/// connections that the pages need.
static WRITING: Semaphore = Semaphore::const_new(8);
/// How long to wait before each new try. A notice is saved in one step, so nobody gets it twice.
const TRY_AGAIN_AFTER: [u64; 3] = [1, 5, 30];

#[derive(Debug)]
enum Notice {
    /// About a post, a community or a person.
    About { kind: Kind, sender: i64, reference: i64, to: Vec<i64> },
    /// The people whose usernames are in a text. The one in `told` already got a notice about it.
    Mentioned { kind: Kind, sender: i64, reference: i64, names: Vec<String>, told: Option<i64> },
    /// About a campus event: to its organiser, or for a cancelled one to those who joined.
    Event { kind: Kind, event: Uuid },
    /// To the author of a reported post.
    PostRemoved { report: Uuid },
}

/// Tells people after the request was answered. Nobody hears about what they did themselves, or from
/// someone they blocked or muted.
pub fn tell(app: &App, kind: Kind, sender: i64, reference: i64, to: impl IntoIterator<Item = i64>) {
    send(app, Notice::About { kind, sender, reference, to: to.into_iter().collect() });
}

pub fn tell_mentioned(app: &App, kind: Kind, sender: i64, reference: i64, content: &str, told: Option<i64>) {
    let mut names = text::mentions(content);
    // "@all" means everyone who is invited to a community event.
    names.retain(|name| name != "all");
    if !names.is_empty() {
        send(app, Notice::Mentioned { kind, sender, reference, names, told });
    }
}

pub fn tell_about_event(app: &App, kind: Kind, event: Uuid) {
    send(app, Notice::Event { kind, event });
}

pub fn tell_post_removed(app: &App, report: Uuid) {
    send(app, Notice::PostRemoved { report });
}

/// The server waits for this when it stops.
fn send(app: &App, notice: Notice) {
    let working = app.clone();
    app.tasks.spawn(async move {
        for wait in TRY_AGAIN_AFTER.into_iter().map(Some).chain([None]) {
            if notice.save(&working).await.is_ok() {
                return;
            }
            let Some(wait) = wait else { break };
            tokio::time::sleep(Duration::from_secs(wait)).await;
        }
        tracing::error!("a notice is lost: {notice:?}");
    });
}

/// Tells the open apps only that something is new. They ask for the list when it is on screen, so many
/// likes at once do not send the same row again and again.
async fn announce(app: &App, to: &[i64], kind: Kind, actor: Option<i64>) {
    let mut news = json!({ "type": kind.name() });
    if let Some(actor) = actor {
        news["actor_id"] = actor.into();
    }
    app.live.send(to, "notification:new", news).await;
}

impl Notice {
    async fn save(&self, app: &App) -> Result<()> {
        let _turn = WRITING.acquire().await;
        match self {
            Notice::About { kind, sender, reference, to } => save_about(app, *kind, *sender, *reference, to).await,
            Notice::Mentioned { kind, sender, reference, names, told } => {
                let mut to = sqlx::query_scalar!(
                    "SELECT u.user_id FROM users u WHERE lower(u.user_name) = ANY($1) AND u.delete_after IS NULL
                        -- Only the admins and the guests of a community event know about it.
                        AND ($2 <> 'community_event_mention'
                            OR EXISTS (SELECT 1 FROM community_event_guests g
                                WHERE g.community_event_id = $3 AND g.user_id = u.user_id)
                            OR EXISTS (SELECT 1 FROM community_events e
                                JOIN community_members m ON m.community_id = e.community_id AND m.role = 'ADMIN'
                                WHERE e.id = $3 AND m.user_id = u.user_id))",
                    names,
                    kind.name(),
                    *reference
                )
                .fetch_all(&app.write)
                .await?;
                to.retain(|id| Some(*id) != *told);
                save_about(app, *kind, *sender, *reference, &to).await
            }
            Notice::Event { kind, event } => {
                let told = sqlx::query_scalar!(
                    "INSERT INTO notifications (type, sender_user_id, recipient_user_id, event_id)
                    SELECT $2, e.user_id, who.id, e.id FROM events e
                    CROSS JOIN LATERAL (
                        SELECT e.user_id AS id WHERE $2 <> 'event_cancelled'
                        UNION ALL SELECT p.user_id FROM event_participants p
                            WHERE $2 = 'event_cancelled' AND p.event_id = e.id AND p.user_id <> e.user_id
                    ) who
                    WHERE e.id = $1
                    ON CONFLICT (event_id, type, recipient_user_id) WHERE event_id IS NOT NULL
                        DO UPDATE SET created_at = EXCLUDED.created_at
                    RETURNING recipient_user_id",
                    event,
                    kind.name()
                )
                .fetch_all(&app.write)
                .await?;
                announce(app, &told, *kind, None).await;
                Ok(())
            }
            Notice::PostRemoved { report } => {
                let told = sqlx::query_scalar!(
                    "INSERT INTO notifications (type, sender_user_id, recipient_user_id, report_id)
                    SELECT $2, r.reported_user_id, r.reported_user_id, r.id FROM reports r
                    WHERE r.id = $1 AND r.reported_user_id IS NOT NULL RETURNING recipient_user_id",
                    report,
                    Kind::PostRemoved.name()
                )
                .fetch_all(&app.write)
                .await?;
                announce(app, &told, Kind::PostRemoved, None).await;
                Ok(())
            }
        }
    }
}

async fn save_about(app: &App, kind: Kind, sender: i64, reference: i64, to: &[i64]) -> Result<()> {
    // A post has one row for all its likes and one for all its reposts.
    static SAVE: LazyLock<[String; 2]> = LazyLock::new(|| {
        [
            "(recipient_user_id, type, reference_id) WHERE type IN ('like', 'repost')",
            "(recipient_user_id, type, reference_id, sender_user_id) WHERE type NOT IN ('like', 'repost')",
        ]
        .map(|once| {
            // Editing a text looks for mentions again. People who were already told keep the row they have.
            format!(
                "INSERT INTO notifications (type, sender_user_id, recipient_user_id, reference_id)
                SELECT $1, $2, u.user_id, $3 FROM users u
                WHERE u.user_id = ANY($4) AND u.user_id <> $2 AND {}
                    AND NOT ($1 = 'like' AND EXISTS (
                        SELECT 1 FROM user_settings s WHERE s.user_id = u.user_id AND NOT s.like_notices))
                ORDER BY u.user_id
                ON CONFLICT {once} DO UPDATE
                    SET sender_user_id = EXCLUDED.sender_user_id, created_at = EXCLUDED.created_at
                    WHERE notifications.type <> 'mention'
                RETURNING recipient_user_id",
                wants("u.user_id", "$2")
            )
        })
    });
    if to.is_empty() {
        return Ok(());
    }
    let [together, each] = &*SAVE;
    let save = if matches!(kind, Kind::Like | Kind::Repost) { together } else { each };
    let told: Vec<i64> = sqlx::query_scalar(AssertSqlSafe(save.as_str()))
        .bind(kind.name())
        .bind(sender)
        .bind(reference)
        .bind(to)
        .fetch_all(&app.write)
        .await?;
    announce(app, &told, kind, Some(sender)).await;
    Ok(())
}

/// Reminds people one day before an event that they joined earlier than that.
pub async fn remind_of_events(app: App) -> Result<()> {
    let told = sqlx::query_scalar!(
        "WITH found AS (
            UPDATE event_participants p SET reminded_for = e.start_time FROM events e
            WHERE e.id = p.event_id AND e.status = 'approved'
                AND e.start_time > now() AND e.start_time <= now() + interval '1 day'
                AND p.joined_at < e.start_time - interval '1 day' AND p.reminded_for IS DISTINCT FROM e.start_time
            RETURNING e.user_id AS organiser, p.user_id AS recipient, e.id AS event
        )
        INSERT INTO notifications (type, sender_user_id, recipient_user_id, event_id)
        SELECT 'event_reminder', organiser, recipient, event FROM found
        ON CONFLICT (event_id, type, recipient_user_id) WHERE event_id IS NOT NULL
            DO UPDATE SET created_at = EXCLUDED.created_at
        RETURNING recipient_user_id"
    )
    .fetch_all(&app.write)
    .await?;
    announce(&app, &told, Kind::EventReminder, None).await;
    Ok(())
}

/// Deletes notices after half a year. Requests stay, because they wait for an answer.
pub async fn delete_old(app: App) -> Result<()> {
    loop {
        let deleted = sqlx::query!(
            "DELETE FROM notifications WHERE id = ANY(ARRAY(
                SELECT id FROM notifications WHERE created_at < now() - interval '180 days'
                    AND type NOT IN ('follow_request', 'community_request') LIMIT 10000))"
        )
        .execute(&app.write)
        .await?;
        if deleted.rows_affected() < 10_000 {
            return Ok(());
        }
    }
}

// Reading ---------------------------------------------------------------------------------------

/// The rows of the reader $1 that still make sense. The actor of a like or repost is the newest person who
/// still likes or reposts the post, so an undone like is never shown. OFFSET 0 makes Postgres look up one
/// row at a time. Without it, it reads all followers of the reader and all photos of the app first.
static ITEMS: LazyLock<String> = LazyLock::new(|| {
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
struct Actor {
    user_id: i64,
    username: String,
    avatar_url: String,
    is_private: bool,
    is_following: bool,
}

#[derive(Serialize)]
struct Item {
    id: i64,
    r#type: String,
    reference_id: i64,
    created_at: String,
    is_new: bool,
    actor: Actor,
    /// How many more people did the same.
    others: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    text: Option<String>,
    has_media: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    event_id: Option<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    event_start: Option<String>,
}

#[derive(Serialize)]
struct List {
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
struct Which {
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

async fn list(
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

async fn read_at(app: &App, me: i64) -> Result<DateTime<Utc>> {
    Ok(sqlx::query_scalar!("SELECT activity_read_at FROM user_settings WHERE user_id = $1", me)
        .fetch_one(&app.read)
        .await?)
}

async fn count_new(State(app): State<App>, me: Me) -> Result<Json<Value>> {
    static COUNT: LazyLock<String> = LazyLock::new(|| {
        format!(
            "SELECT count(*) FROM (SELECT 1 {} AND n.created_at > mine.activity_read_at LIMIT {NEW_MOST}) AS new",
            *ITEMS
        )
    });
    let count: i64 = sqlx::query_scalar(AssertSqlSafe(COUNT.as_str())).bind(me.id).fetch_one(&app.read).await?;
    Ok(Json(json!({ "count": count })))
}

async fn mark_read(State(app): State<App>, me: Me) -> Result<Json<Value>> {
    sqlx::query!("UPDATE user_settings SET activity_read_at = now() WHERE user_id = $1", me.id)
        .execute(&app.write)
        .await?;
    Ok(Json(json!({ "message": "activity marked as read" })))
}

async fn remove(State(app): State<App>, me: Me, Path(id): Path<i64>) -> Result<Json<Value>> {
    let gone = sqlx::query!("DELETE FROM notifications WHERE id = $1 AND recipient_user_id = $2", id, me.id)
        .execute(&app.write)
        .await?;
    if gone.rows_affected() == 0 {
        return Err(not_found("notice_not_found", "notification not found"));
    }
    Ok(Json(json!({ "message": "notification deleted successfully" })))
}
