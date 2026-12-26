use super::{
    archive_old::DAY_POST_LASTS,
    content::{
        EVERYONE, check_content, check_media, check_media_count, check_reply_permission, read_gifs, save_hashtags,
        save_media,
    },
    poll::{read_poll, save_poll},
    post::{POST, Post, REPLY, add_to, find, forget, hold},
    view,
    visible::{can_see, find_visible},
};
use crate::{
    app::App,
    features::{
        activity::{self, kind::Kind},
        people,
    },
    platform::{
        error::{Error, Result, forbidden, invalid, not_found},
        files::Place,
        http::{Form, Me},
    },
};
use axum::{
    Json,
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use chrono::Utc;
use serde_json::json;
use sqlx::PgExecutor;
use uuid::Uuid;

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

async fn check_member(db: impl PgExecutor<'_>, me: i64, community: i64) -> Result<()> {
    let member = sqlx::query_scalar!(
        r#"SELECT EXISTS (SELECT 1 FROM community_members m
            WHERE m.community_id = c.community_id AND m.user_id = $2) AS "member!"
        FROM communities c WHERE c.community_id = $1"#,
        community,
        me
    )
    .fetch_optional(db)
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

/// Refuses who may not write in a community: banned, or not in a private one.
pub(super) async fn may_write_in(db: impl PgExecutor<'_>, me: i64, community: i64) -> Result<()> {
    let place = sqlx::query!(
        r#"SELECT visibility = 'PUBLIC' AS "public!",
            EXISTS (SELECT 1 FROM community_members m WHERE m.community_id = $1 AND m.user_id = $2) AS "member!",
            EXISTS (SELECT 1 FROM community_bans b WHERE b.community_id = $1 AND b.user_id = $2) AS "banned!"
        FROM communities WHERE community_id = $1"#,
        community,
        me
    )
    .fetch_optional(db)
    .await?
    .ok_or_else(|| not_found("community_not_found", "community not found"))?;
    if place.banned {
        return Err(banned());
    }
    if !place.public && !place.member {
        return Err(forbidden("members_only", "you must be a member of the community to write here"));
    }
    Ok(())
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
        may_write_in(&app.read, me, community).await?;
    }
    if can_see(app, me, parent.id).await? { Ok(()) } else { Err(gone()) }
}

pub(super) async fn new_post(State(app): State<App>, me: Me, form: Form) -> Result<Response> {
    create(&app, me.id, form, None).await
}

/// Answers a form with a new post, reply or quote. Everything is checked before the files are stored.
pub async fn create(app: &App, me: i64, form: Form, community: Option<i64>) -> Result<Response> {
    let files = form.files("files");
    let gifs = read_gifs(&form)?;
    check_media_count(files.len() + gifs.len())?;
    files.iter().try_for_each(check_media)?;
    let poll = read_poll(&form)?;
    let content = form.text("content").trim();
    if content.is_empty() && files.is_empty() && gifs.is_empty() && poll.is_none() {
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
        check_member(&app.read, me, community).await?;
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
        // Asked again, because storing the files can take minutes: an admin may have banned this person or taken
        // the post out of the community.
        let community = match &parent {
            Some(parent) => {
                hold(&mut change, parent.id).await?;
                let now = sqlx::query_scalar!("SELECT community_id FROM threads WHERE thread_id = $1", parent.id)
                    .fetch_one(&mut *change)
                    .await?;
                if let Some(community) = now {
                    may_write_in(&mut *change, me, community).await?;
                }
                now
            }
            None => {
                if let Some(community) = community {
                    check_member(&mut *change, me, community).await?;
                }
                community
            }
        };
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
            community,
            event,
            ends_at,
            ends_at.map(|_| "day")
        )
        .fetch_one(&mut *change)
        .await?;
        save_media(&mut change, id, &files, &stored, &gifs).await?;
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
        forget(app, &[parent.id]).await;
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
