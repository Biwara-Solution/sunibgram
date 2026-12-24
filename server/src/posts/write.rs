//! Making, changing and deleting posts.

use std::collections::BTreeSet;

use axum::{
    Json, Router,
    extract::State,
    http::StatusCode,
    middleware::from_fn_with_state,
    response::{IntoResponse, Response},
    routing::{get, patch, post, put},
};
use chrono::{DateTime, TimeDelta, Utc};
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::{AssertSqlSafe, PgConnection};
use uuid::Uuid;

use super::{
    POST, Post, REPLY,
    archive::DAY_POST_LASTS,
    find, for_you, forget, forget_numbers, post_not_found, view,
    visible::{can_see, find_visible},
};
use crate::{
    activity::{self, Kind},
    app::App,
    core::{
        error::{Error, Result, forbidden, invalid, not_found},
        files::{Place, check_image, check_size},
        http::{Form, Json as Body, Me, Path, Upload, once},
        photos, text,
    },
    people,
};

pub const CONTENT_MOST: usize = 500;
const MEDIA_MOST: usize = 4;
const EVERYONE: &str = "EVERYONE";

pub fn routes(app: &App) -> Router<App> {
    Router::new()
        .route("/threads", get(for_you::read).merge(post(new_post).layer(from_fn_with_state(app.clone(), once))))
        .route("/threads/{id}", put(edit).delete(delete))
        .route("/threads/{id}/reply-permission", patch(set_reply_permission))
}

// Rules -----------------------------------------------------------------------------------------

fn check_content(content: &str) -> Result<()> {
    if text::length(content) > CONTENT_MOST {
        return Err(invalid("content_too_long", format!("content must be {CONTENT_MOST} characters or less")));
    }
    Ok(())
}

fn check_media_count(count: usize) -> Result<()> {
    if count > MEDIA_MOST {
        return Err(Error::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "too_many_files",
            format!("thread can have at most {MEDIA_MOST} media items"),
        ));
    }
    Ok(())
}

fn check_media(file: &Upload) -> Result<()> {
    let extension = file.extension();
    let known = [".jpg", ".jpeg", ".png", ".webp", ".gif", ".mp4", ".mov", ".avi"];
    if !known.contains(&extension.as_str()) {
        return Err(invalid("file_type", format!("unsupported file type: {}", file.name)));
    }
    check_size(file, 5)?;
    match photos::kind(&file.data)? {
        "image/jpeg" | "image/png" | "image/webp" | "image/gif" | "video/mp4" | "video/quicktime"
        | "video/x-msvideo" => Ok(()),
        kind => Err(invalid("file_type", format!("media content type {kind} is not allowed"))),
    }
}

fn check_reply_permission(permission: &str) -> Result<()> {
    if matches!(permission, EVERYONE | "FOLLOWING" | "MUTUAL") {
        return Ok(());
    }
    Err(invalid("bad_request", "invalid reply_permission"))
}

struct NewPoll {
    question: String,
    ends_at: DateTime<Utc>,
    labels: Vec<String>,
    images: Vec<Upload>,
}

const POLL_FIELDS: [&str; 3] = ["poll_question", "poll_options", "poll_duration_seconds"];

/// None when the form has no poll.
fn read_poll(form: &Form) -> Result<Option<NewPoll>> {
    let question = form.text("poll_question").trim().to_owned();
    let labels: Vec<String> = form.texts("poll_options").iter().map(|label| label.trim().to_owned()).collect();
    let lasts = form.text("poll_duration_seconds").trim();
    if question.is_empty() && labels.is_empty() && lasts.is_empty() {
        return Ok(None);
    }
    let wrong = |message: &str| invalid("bad_poll", message);
    let Ok(lasts) = lasts.parse::<i64>() else {
        return Err(wrong("poll_duration_seconds is required and must be an integer"));
    };
    if text::length(&question) > 280 {
        return Err(wrong("poll question must be 280 characters or less"));
    }
    match labels.len() {
        0 | 1 => return Err(wrong("poll must have at least 2 options")),
        2..=4 => {}
        _ => return Err(wrong("poll can have at most 4 options")),
    }
    for label in &labels {
        match text::length(label) {
            0 => return Err(wrong("poll option label is required")),
            1..=25 => {}
            _ => return Err(wrong("poll option label must be 25 characters or less")),
        }
    }
    if lasts < 300 {
        return Err(wrong("poll duration must be at least 300 seconds"));
    }
    if lasts > 604_800 {
        return Err(wrong("poll duration must be at most 604800 seconds"));
    }
    let images = form.files("poll_option_images");
    if !images.is_empty() && images.len() != labels.len() {
        return Err(wrong("poll option images must align with labels"));
    }
    images.iter().try_for_each(check_image)?;
    Ok(Some(NewPoll { question, ends_at: Utc::now() + TimeDelta::seconds(lasts), labels, images }))
}

/// Lets the organiser and the people who joined post to an event.
async fn check_event(app: &App, me: i64, event: Uuid) -> Result<()> {
    let event = sqlx::query!(
        r#"SELECT status = 'approved' AS "open!", user_id = $2
                OR EXISTS (SELECT 1 FROM event_participants p WHERE p.event_id = e.id AND p.user_id = $2) AS "joined!"
        FROM events e WHERE id = $1"#,
        event,
        me
    )
    .fetch_optional(&app.read)
    .await?
    .filter(|event| event.open || event.joined)
    .ok_or_else(|| not_found("event_not_found", "event not found"))?;
    if !event.open {
        return Err(invalid("event_not_open", "event is not open"));
    }
    if !event.joined {
        return Err(invalid("join_event_first", "you must join the event before posting"));
    }
    Ok(())
}

async fn check_member(app: &App, me: i64, community: i64) -> Result<()> {
    let member = sqlx::query_scalar!(
        r#"SELECT EXISTS (SELECT 1 FROM community_members m
            WHERE m.community_id = c.community_id AND m.user_id = $2) AS "member!"
        FROM communities c WHERE c.community_id = $1"#,
        community,
        me
    )
    .fetch_optional(&app.read)
    .await?;
    match member {
        Some(true) => Ok(()),
        Some(false) => Err(forbidden("members_only", "forbidden")),
        None => Err(not_found("community_not_found", "community not found")),
    }
}

pub fn banned() -> Error {
    forbidden("banned", "forbidden: you are banned from this community")
}

/// Says whether this person may answer a post, and why not.
async fn check_reply(app: &App, me: i64, parent: &Post) -> Result<()> {
    let gone = || not_found("post_not_found", "parent thread not found");
    if parent.is_day_post() {
        return Err(invalid("answer_with_message", "answer a 24-hour post with a message"));
    }
    people::may_see(app, me, parent.user_id).await?;
    let root = match parent.root_id {
        Some(root) => find(app, root).await.map_err(|_| not_found("post_not_found", "root thread not found"))?,
        None => parent.clone(),
    };
    if root.user_id != me && root.reply_permission != EVERYONE {
        let follows = sqlx::query!(
            r#"SELECT EXISTS (SELECT 1 FROM follows WHERE follower_id = $1 AND following_id = $2) AS "author!",
                EXISTS (SELECT 1 FROM follows WHERE follower_id = $2 AND following_id = $1) AS "back!""#,
            root.user_id,
            me
        )
        .fetch_one(&app.read)
        .await?;
        if !follows.author || root.reply_permission == "MUTUAL" && !follows.back {
            return Err(forbidden("cannot_reply", "not allowed to reply to this thread"));
        }
    }
    if let Some(community) = parent.community_id {
        let place = sqlx::query!(
            r#"SELECT visibility = 'PUBLIC' AS "public!",
                EXISTS (SELECT 1 FROM community_members m WHERE m.community_id = $1 AND m.user_id = $2) AS "member!",
                EXISTS (SELECT 1 FROM community_bans b WHERE b.community_id = $1 AND b.user_id = $2) AS "banned!"
            FROM communities WHERE community_id = $1"#,
            community,
            me
        )
        .fetch_optional(&app.read)
        .await?
        .ok_or_else(|| not_found("community_not_found", "community not found"))?;
        if place.banned {
            return Err(banned());
        }
        if !place.public && !place.member {
            return Err(forbidden("members_only", "you must be a member of the community to reply"));
        }
    }
    if can_see(app, me, parent.id).await? { Ok(()) } else { Err(gone()) }
}

// Saving ----------------------------------------------------------------------------------------

/// Adds to a counter of a post. A change must do this last: until it ends, everyone else who likes or
/// answers the same post waits.
pub async fn add_to(change: &mut PgConnection, column: &'static str, id: i64, by: i32) -> Result<()> {
    let add = format!("UPDATE threads SET {column} = GREATEST({column} + $2, 0) WHERE thread_id = $1");
    sqlx::query(AssertSqlSafe(add)).bind(id).bind(by).execute(change).await?;
    Ok(())
}

async fn save_media(change: &mut PgConnection, post: i64, files: &[Upload], names: &[String]) -> Result<()> {
    let (widths, heights): (Vec<i32>, Vec<i32>) = files.iter().map(|file| photos::size(&file.data)).unzip();
    sqlx::query!(
        "INSERT INTO thread_media (thread_id, object_name, width, height)
        SELECT $1, file.name, file.width, file.height
        FROM unnest($2::text[], $3::integer[], $4::integer[]) WITH ORDINALITY AS file (name, width, height, place)
        ORDER BY place",
        post,
        names,
        &widths,
        &heights
    )
    .execute(change)
    .await?;
    Ok(())
}

async fn save_hashtags(change: &mut PgConnection, post: i64, content: &str) -> Result<()> {
    let names = text::hashtags(content);
    if names.is_empty() {
        return Ok(());
    }
    // The names are in order, so two posts with the same new hashtags never wait for each other.
    sqlx::query!("INSERT INTO hashtags (name) SELECT unnest($1::text[]) ON CONFLICT DO NOTHING", &names)
        .execute(&mut *change)
        .await?;
    sqlx::query!(
        "INSERT INTO thread_hashtags (thread_id, hashtag_id) SELECT $1, id FROM hashtags WHERE name = ANY($2)
        ON CONFLICT DO NOTHING",
        post,
        &names as &[String]
    )
    .execute(change)
    .await?;
    Ok(())
}

async fn save_poll(change: &mut PgConnection, post: i64, poll: &NewPoll, images: &[String]) -> Result<()> {
    let id = sqlx::query_scalar!(
        "INSERT INTO thread_polls (thread_id, question, ends_at) VALUES ($1, $2, $3) RETURNING poll_id",
        post,
        poll.question,
        poll.ends_at
    )
    .fetch_one(&mut *change)
    .await?;
    sqlx::query!(
        "INSERT INTO thread_poll_options (poll_id, label, object_name, position)
        SELECT $1, option.label, COALESCE(option.image, ''), option.place - 1
        FROM unnest($2::text[], $3::text[]) WITH ORDINALITY AS option (label, image, place)",
        id,
        &poll.labels,
        images
    )
    .execute(change)
    .await?;
    Ok(())
}

// Making ----------------------------------------------------------------------------------------

async fn new_post(State(app): State<App>, me: Me, form: Form) -> Result<Response> {
    create(&app, me.id, form, None).await
}

/// Answers a form with a new post, reply or quote. Everything is checked before the files are stored.
pub async fn create(app: &App, me: i64, form: Form, community: Option<i64>) -> Result<Response> {
    let files = form.files("files");
    check_media_count(files.len())?;
    files.iter().try_for_each(check_media)?;
    let poll = read_poll(&form)?;
    let content = form.text("content").trim();
    if content.is_empty() && files.is_empty() && poll.is_none() {
        return Err(invalid("post_empty", "post is empty"));
    }
    check_content(content)?;
    let event = match form.text("event_id").trim() {
        "" => None,
        id => Some(id.parse::<Uuid>().map_err(|_| invalid("bad_request", "invalid event id"))?),
    };
    if let Some(event) = event {
        check_event(app, me, event).await?;
    }
    let (parent, quote) = (form.number("parent_id")?, form.number("quote_id")?);
    let for_a_day = form.text("day") == "true";
    let permission = form.text("reply_permission").trim();
    if !permission.is_empty() {
        check_reply_permission(permission)?;
        if parent.is_some() {
            return Err(invalid("bad_request", "reply_permission can only be set on root threads"));
        }
    }
    let permission = if permission.is_empty() { EVERYONE } else { permission };
    if poll.is_some() && parent.is_some() {
        return Err(invalid("poll_in_reply", "polls are only allowed on post-type threads"));
    }
    if poll.is_some() && for_a_day {
        return Err(invalid("poll_in_day_post", "a 24-hour post cannot have a poll"));
    }
    if let Some(community) = community {
        if parent.is_some() {
            return Err(invalid("bad_request", "a reply goes to the community of its post"));
        }
        if for_a_day {
            return Err(invalid("day_post_in_community", "a post in a community cannot be a 24-hour post"));
        }
        if permission != EVERYONE {
            return Err(invalid("bad_request", "members can reply in a community"));
        }
        check_member(app, me, community).await?;
    }
    let quoted = match quote {
        Some(_) if parent.is_some() => return Err(invalid("bad_request", "a reply cannot quote a post")),
        Some(id) => Some(find_visible(app, me, id).await?),
        None => None,
    };
    if quoted.as_ref().is_some_and(|quoted| quoted.is_day_post() && quoted.user_id != me) {
        return Err(invalid("day_post_of_other", "only the author can quote a 24-hour post"));
    }
    let parent = match parent {
        Some(_) if for_a_day => return Err(invalid("bad_request", "a reply cannot be a 24-hour post")),
        Some(id) => {
            let gone = |error: Error| match error.is("post_not_found") {
                true => not_found("post_not_found", "parent thread not found"),
                false => error,
            };
            let mut parent = find(app, id).await.map_err(gone)?;
            // An answer to a repost belongs to the post behind it.
            if let Some(original) = parent.original_id.filter(|_| parent.is_repost()) {
                parent = find(app, original).await.map_err(gone)?;
            }
            check_reply(app, me, &parent).await?;
            Some(parent)
        }
        None => None,
    };

    let mut stored = app.files.store_all(Place::Post, &files).await?;
    let mut images = Vec::new();
    if let Some(poll) = &poll {
        images = match app.files.store_all(Place::Poll, &poll.images).await {
            Ok(images) => images,
            Err(error) => {
                app.files.drop(&stored).await;
                return Err(error);
            }
        };
    }
    let ends_at = for_a_day.then(|| Utc::now() + DAY_POST_LASTS);
    let saving = async {
        let mut change = app.write.begin().await?;
        let id = sqlx::query_scalar!(
            "INSERT INTO threads (user_id, type, content, reply_permission, parent_id, root_id, original_thread_id,
                community_id, event_id, archived_at, archive_rule)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11) RETURNING thread_id",
            me,
            if parent.is_some() { REPLY } else { POST },
            content,
            permission,
            parent.as_ref().map(|parent| parent.id),
            parent.as_ref().map(|parent| parent.root_id.unwrap_or(parent.id)),
            quoted.as_ref().map(|quoted| quoted.id),
            parent.as_ref().map_or(community, |parent| parent.community_id),
            event,
            ends_at,
            ends_at.map(|_| "day")
        )
        .fetch_one(&mut *change)
        .await?;
        save_media(&mut change, id, &files, &stored).await?;
        save_hashtags(&mut change, id, content).await?;
        if let Some(poll) = &poll {
            save_poll(&mut change, id, poll, &images).await?;
        }
        if let Some(parent) = &parent {
            add_to(&mut change, "comment_count", parent.id, 1).await?;
        }
        change.commit().await?;
        Ok::<i64, Error>(id)
    };
    let id = match saving.await {
        Ok(id) => id,
        Err(error) => {
            stored.append(&mut images);
            app.files.drop(&stored).await;
            return Err(error);
        }
    };
    let told = if let Some(parent) = &parent {
        forget_numbers(app, &[parent.id]).await;
        activity::tell(app, Kind::Comment, me, id, [parent.user_id]);
        Some(parent.user_id)
    } else if let Some(quoted) = &quoted {
        activity::tell(app, Kind::Quote, me, id, [quoted.user_id]);
        Some(quoted.user_id)
    } else {
        None
    };
    activity::tell_mentioned(app, Kind::Mention, me, id, content, told);
    // The post is saved. An error now would make the app send it again.
    Ok(match view::one(app, me, id).await {
        Ok(item) => (StatusCode::CREATED, Json(item)).into_response(),
        Err(_) => (StatusCode::CREATED, Json(json!({ "id": id }))).into_response(),
    })
}

// Changing --------------------------------------------------------------------------------------

fn not_yours() -> Error {
    forbidden("not_yours", "forbidden")
}

pub async fn find_own(app: &App, me: i64, id: i64) -> Result<Post> {
    let post = find(app, id).await?;
    if post.user_id == me { Ok(post) } else { Err(not_yours()) }
}

/// The photos that stay, sent as several fields or as one with commas. None when the app says nothing.
fn read_kept(form: &Form) -> Result<Option<BTreeSet<i64>>> {
    if form.sent("keep_media_ids").is_none() {
        return Ok(None);
    }
    let ids = form.texts("keep_media_ids").iter().flat_map(|ids| ids.split(',')).map(str::trim);
    let ids = ids.filter(|id| !id.is_empty()).map(str::parse).collect::<std::result::Result<_, _>>();
    ids.map(Some).map_err(|_| invalid("bad_request", "invalid keep_media_ids"))
}

async fn edit(State(app): State<App>, me: Me, Path(id): Path<i64>, form: Form) -> Result<Json<Value>> {
    if POLL_FIELDS.iter().any(|field| form.sent(field).is_some()) || form.file("poll_option_images").is_some() {
        return Err(invalid("poll_fixed", "poll cannot be edited"));
    }
    let content = form.text("content").trim();
    check_content(content)?;
    let own = find_own(&app, me.id, id).await?;
    if own.is_repost() {
        return Err(invalid("bad_request", "cannot edit a repost"));
    }
    let files = form.files("files");
    files.iter().try_for_each(check_media)?;
    let had: BTreeSet<i64> = own.media.iter().map(|media| media.id).collect();
    let keep = match read_kept(&form)? {
        Some(keep) => keep,
        None if files.is_empty() => had.clone(),
        None => BTreeSet::new(),
    };
    check_media_count(keep.len() + files.len())?;
    if !keep.is_subset(&had) {
        return Err(not_found("media_not_found", "media not found"));
    }
    if content.is_empty() && keep.is_empty() && files.is_empty() && own.poll.is_none() {
        return Err(invalid("post_empty", "post is empty"));
    }
    let stored = app.files.store_all(Place::Post, &files).await?;
    let keep: Vec<i64> = keep.into_iter().collect();
    let saving = async {
        let mut change = app.write.begin().await?;
        sqlx::query!("UPDATE threads SET content = $2, updated_at = now() WHERE thread_id = $1", id, content)
            .execute(&mut *change)
            .await?;
        sqlx::query!("DELETE FROM thread_media WHERE thread_id = $1 AND media_id <> ALL($2)", id, &keep)
            .execute(&mut *change)
            .await?;
        save_media(&mut change, id, &files, &stored).await?;
        sqlx::query!("DELETE FROM thread_hashtags WHERE thread_id = $1", id).execute(&mut *change).await?;
        save_hashtags(&mut change, id, content).await?;
        change.commit().await?;
        Ok::<(), Error>(())
    };
    if let Err(error) = saving.await {
        app.files.drop(&stored).await;
        return Err(error);
    }
    forget(&app, &[id]).await;
    Ok(Json(json!({ "message": "thread updated successfully" })))
}

#[derive(Deserialize)]
struct WhoCanReply {
    reply_permission: String,
}

async fn set_reply_permission(
    State(app): State<App>,
    me: Me,
    Path(id): Path<i64>,
    Body(wish): Body<WhoCanReply>,
) -> Result<Json<Value>> {
    check_reply_permission(&wish.reply_permission)?;
    let own = find_own(&app, me.id, id).await?;
    if own.kind != POST {
        return Err(invalid("bad_request", "reply_permission can only be set on root threads"));
    }
    if own.community_id.is_some() {
        return Err(invalid("bad_request", "members can reply in a community"));
    }
    sqlx::query!("UPDATE threads SET reply_permission = $2 WHERE thread_id = $1", id, wish.reply_permission)
        .execute(&app.write)
        .await?;
    forget(&app, &[id]).await;
    Ok(Json(json!({ "message": "reply permission updated successfully" })))
}

async fn delete(State(app): State<App>, me: Me, Path(id): Path<i64>) -> Result<Json<Value>> {
    find_own(&app, me.id, id).await?;
    remove(&app, id).await?;
    Ok(Json(json!({ "message": "thread deleted successfully" })))
}

/// Deletes a post, its reposts and, through the links of the tables, its likes, saves, files and poll.
/// Replies stay.
pub async fn remove(app: &App, id: i64) -> Result<()> {
    let mut change = app.write.begin().await?;
    let gone =
        sqlx::query!("DELETE FROM threads WHERE thread_id = $1 RETURNING type, parent_id, original_thread_id", id)
            .fetch_optional(&mut *change)
            .await?;
    let Some(gone) = gone else { return Ok(()) };
    let counted = if gone.r#type == super::REPOST {
        gone.original_thread_id.map(|original| ("repost_count", original))
    } else {
        sqlx::query!("DELETE FROM threads WHERE type = 'REPOST' AND original_thread_id = $1", id)
            .execute(&mut *change)
            .await?;
        gone.parent_id.map(|parent| ("comment_count", parent))
    };
    if let Some((column, other)) = counted {
        add_to(&mut change, column, other, -1).await?;
    }
    change.commit().await?;
    forget(app, &[id]).await;
    if let Some((_, other)) = counted {
        forget_numbers(app, &[other]).await;
    }
    Ok(())
}

/// Takes a post out of a community and leaves it on the profile of its author. A post from a private
/// community would then be public, and a reply has no place of its own, so these are deleted. The caller
/// checks that an admin of the community asks.
pub async fn remove_from_community(app: &App, community: i64, id: i64) -> Result<()> {
    let post = find(app, id).await?;
    if post.community_id != Some(community) {
        return Err(post_not_found());
    }
    let public = sqlx::query_scalar!(
        r#"SELECT visibility = 'PUBLIC' AS "public!" FROM communities WHERE community_id = $1"#,
        community
    )
    .fetch_one(&app.write)
    .await?;
    if !public || post.parent_id.is_some() {
        return remove(app, id).await;
    }
    let mut change = app.write.begin().await?;
    let changed = sqlx::query_scalar!(
        "WITH talk AS (SELECT thread_id FROM threads WHERE thread_id = $1 OR root_id = $1)
        UPDATE threads SET community_id = NULL WHERE thread_id IN (
            SELECT thread_id FROM talk
            UNION ALL
            SELECT t.thread_id FROM threads t JOIN talk ON t.original_thread_id = talk.thread_id AND t.type = 'REPOST'
        ) RETURNING thread_id",
        id
    )
    .fetch_all(&mut *change)
    .await?;
    sqlx::query!("UPDATE communities SET pinned_thread_id = NULL WHERE pinned_thread_id = $1", id)
        .execute(&mut *change)
        .await?;
    change.commit().await?;
    forget(app, &changed).await;
    Ok(())
}
