//! The comments on an event of a community, and the one that an admin pins.

use axum::{
    Json, Router,
    extract::State,
    http::StatusCode,
    routing::{get, post, put},
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::{Access, Author, access, author};
use crate::{
    activity::{self, Kind},
    app::App,
    core::{
        error::{Error, Result, forbidden, invalid, not_found},
        http::{Json as Body, Me, Path, Query},
        text,
    },
    people::{
        self,
        blocks::{NextPage, PageCursor},
    },
};

const CONTENT_MOST: usize = 2000;

pub fn routes() -> Router<App> {
    Router::new()
        .route("/community-events/{id}/comments", get(list).post(add))
        .route("/community-events/{id}/comments/{comment}", put(edit).delete(delete))
        .route("/community-events/{id}/comments/{comment}/pin", post(pin).delete(unpin))
}

#[derive(Serialize)]
pub struct Comment {
    id: i64,
    author: Author,
    content: String,
    created_at: String,
}

struct Found {
    id: i64,
    user_id: i64,
    content: String,
    created_at: DateTime<Utc>,
}

async fn views(app: &App, found: Vec<Found>) -> Result<Vec<Comment>> {
    let ids: Vec<i64> = found.iter().map(|comment| comment.user_id).collect();
    let people = people::load(app, &ids).await?;
    let comments = found.into_iter().map(|comment| Comment {
        id: comment.id,
        author: author(app, &people, comment.user_id),
        content: comment.content,
        created_at: text::time(comment.created_at),
    });
    Ok(comments.collect())
}

/// None when the comment is not on this event, or its author is leaving.
async fn row(app: &App, event: i64, comment: i64) -> Result<Option<Found>> {
    Ok(sqlx::query_as!(
        Found,
        "SELECT m.id, m.user_id, m.content, m.created_at FROM community_event_comments m
        JOIN users u ON u.user_id = m.user_id AND u.delete_after IS NULL
        WHERE m.id = $2 AND m.community_event_id = $1",
        event,
        comment
    )
    .fetch_optional(&app.write)
    .await?)
}

pub async fn find(app: &App, event: i64, comment: i64) -> Result<Option<Comment>> {
    let found = row(app, event, comment).await?;
    Ok(views(app, found.into_iter().collect()).await?.pop())
}

fn comment_not_found() -> Error {
    not_found("comment_not_found", "comment not found")
}

fn read_content(content: &str) -> Result<&str> {
    let content = content.trim();
    if content.is_empty() {
        return Err(invalid("comment_required", "comment is required"));
    }
    if text::length(content) > CONTENT_MOST {
        return Err(invalid("comment_too_long", "comment must be 2000 characters or less"));
    }
    Ok(content)
}

async fn must_see(app: &App, event: i64, me: i64, message: &'static str) -> Result<Access> {
    let access = access(app, event, me).await?;
    if !access.sees {
        return Err(forbidden("event_hidden", message));
    }
    Ok(access)
}

async fn must_be_admin(app: &App, event: i64, me: i64, message: &'static str) -> Result<()> {
    if !access(app, event, me).await?.admin {
        return Err(forbidden("community_admins_only", message));
    }
    Ok(())
}

#[derive(Serialize)]
struct Comments {
    data: Vec<Comment>,
    meta: NextPage,
}

/// Newest first.
async fn list(
    State(app): State<App>,
    me: Me,
    Path(event): Path<i64>,
    Query(at): Query<PageCursor>,
) -> Result<Json<Comments>> {
    must_see(&app, event, me.id, "forbidden: you cannot view this event").await?;
    let found = sqlx::query_as!(
        Found,
        "SELECT m.id, m.user_id, m.content, m.created_at FROM community_event_comments m
        JOIN users u ON u.user_id = m.user_id AND u.delete_after IS NULL
        WHERE m.community_event_id = $1 ORDER BY m.created_at DESC, m.id DESC LIMIT $2 OFFSET $3",
        event,
        at.limit(),
        at.offset()
    )
    .fetch_all(&app.read)
    .await?;
    let meta = at.next(found.len());
    Ok(Json(Comments { data: views(&app, found).await?, meta }))
}

#[derive(Deserialize)]
struct Words {
    #[serde(default)]
    content: String,
}

async fn add(
    State(app): State<App>,
    me: Me,
    Path(event): Path<i64>,
    Body(words): Body<Words>,
) -> Result<(StatusCode, Json<Value>)> {
    let content = read_content(&words.content)?;
    let access = must_see(&app, event, me.id, "forbidden: only tagged people can comment").await?;
    let mut change = app.write.begin().await?;
    let id = sqlx::query_scalar!(
        "INSERT INTO community_event_comments (community_event_id, user_id, content) VALUES ($1, $2, $3) RETURNING id",
        event,
        me.id,
        content
    )
    .fetch_one(&mut *change)
    .await?;
    sqlx::query!("UPDATE community_events SET comment_count = comment_count + 1 WHERE id = $1", event)
        .execute(&mut *change)
        .await?;
    change.commit().await?;
    activity::tell_mentioned(&app, Kind::CommunityEventMention, me.id, event, content, None);
    // "@all" from an admin tells everyone who is invited.
    if access.admin && text::mentions(content).iter().any(|name| name == "all") {
        let invited = sqlx::query_scalar!(
            "SELECT i.user_id FROM community_event_invitees i
            JOIN community_events e ON e.id = i.community_event_id
            JOIN communities c ON c.community_id = e.community_id
            WHERE i.community_event_id = $1
                AND NOT EXISTS (SELECT 1 FROM community_bans b
                    WHERE b.community_id = e.community_id AND b.user_id = i.user_id)
                AND (c.visibility = 'PUBLIC' OR EXISTS (SELECT 1 FROM community_members m
                    WHERE m.community_id = e.community_id AND m.user_id = i.user_id))",
            event
        )
        .fetch_all(&app.write)
        .await;
        // The comment is saved. An error now would make the app send it again.
        match invited {
            Ok(invited) => activity::tell(&app, Kind::CommunityEventMention, me.id, event, invited),
            Err(error) => tracing::error!("nobody is told about @all: {error}"),
        }
    }
    let saved = find(&app, event, id).await.ok().flatten();
    let answer = match saved {
        Some(comment) => serde_json::to_value(comment)?,
        None => json!({ "id": id }),
    };
    Ok((StatusCode::CREATED, Json(answer)))
}

async fn edit(
    State(app): State<App>,
    me: Me,
    Path((event, comment)): Path<(i64, i64)>,
    Body(words): Body<Words>,
) -> Result<Json<Comment>> {
    let content = read_content(&words.content)?;
    let found = row(&app, event, comment).await?.ok_or_else(comment_not_found)?;
    if found.user_id != me.id {
        return Err(forbidden("not_yours", "forbidden: you cannot edit this comment"));
    }
    must_see(&app, event, me.id, "forbidden: you cannot view this event").await?;
    sqlx::query!(
        "UPDATE community_event_comments SET content = $2, updated_at = now() WHERE id = $1",
        comment,
        content
    )
    .execute(&app.write)
    .await?;
    Ok(Json(find(&app, event, comment).await?.ok_or_else(comment_not_found)?))
}

async fn delete(State(app): State<App>, me: Me, Path((event, comment)): Path<(i64, i64)>) -> Result<Json<Value>> {
    let found = row(&app, event, comment).await?.ok_or_else(comment_not_found)?;
    let access = access(&app, event, me.id).await?;
    if !access.admin && found.user_id != me.id {
        return Err(forbidden("not_yours", "forbidden: you cannot delete this comment"));
    }
    let mut change = app.write.begin().await?;
    // The link from the event to a pinned comment empties itself.
    let gone =
        sqlx::query!("DELETE FROM community_event_comments WHERE id = $1", comment).execute(&mut *change).await?;
    if gone.rows_affected() > 0 {
        sqlx::query!("UPDATE community_events SET comment_count = GREATEST(comment_count - 1, 0) WHERE id = $1", event)
            .execute(&mut *change)
            .await?;
    }
    change.commit().await?;
    Ok(Json(json!({ "message": "comment deleted successfully" })))
}

async fn pin(State(app): State<App>, me: Me, Path((event, comment)): Path<(i64, i64)>) -> Result<Json<Value>> {
    must_be_admin(&app, event, me.id, "forbidden: only community admins can pin comments").await?;
    row(&app, event, comment).await?.ok_or_else(comment_not_found)?;
    sqlx::query!("UPDATE community_events SET pinned_comment_id = $2 WHERE id = $1", event, comment)
        .execute(&app.write)
        .await?;
    Ok(Json(json!({ "message": "comment pinned successfully" })))
}

async fn unpin(State(app): State<App>, me: Me, Path((event, _)): Path<(i64, i64)>) -> Result<Json<Value>> {
    must_be_admin(&app, event, me.id, "forbidden: only community admins can unpin comments").await?;
    sqlx::query!("UPDATE community_events SET pinned_comment_id = NULL WHERE id = $1", event)
        .execute(&app.write)
        .await?;
    Ok(Json(json!({ "message": "comment unpinned successfully" })))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_comment_has_words() {
        assert_eq!(read_content("  I come  ").unwrap(), "I come");
        assert_eq!(read_content("   ").unwrap_err().code, "comment_required");
        assert_eq!(read_content(&"a".repeat(2001)).unwrap_err().code, "comment_too_long");
    }
}
