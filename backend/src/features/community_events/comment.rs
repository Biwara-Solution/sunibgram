use super::event::{Access, Author, access, author};
use crate::{
    app::App,
    features::people,
    platform::{
        error::{Error, Result, forbidden, invalid, not_found},
        text,
    },
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

const CONTENT_MOST: usize = 2000;

#[derive(Serialize)]
pub struct Comment {
    id: i64,
    author: Author,
    content: String,
    created_at: String,
}

pub(super) struct Found {
    pub(super) id: i64,
    pub(super) user_id: i64,
    pub(super) content: String,
    pub(super) created_at: DateTime<Utc>,
}

pub(super) async fn views(app: &App, found: Vec<Found>) -> Result<Vec<Comment>> {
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
pub(super) async fn row(app: &App, event: i64, comment: i64) -> Result<Option<Found>> {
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

pub(super) fn comment_not_found() -> Error {
    not_found("comment_not_found", "comment not found")
}

pub(super) fn read_content(content: &str) -> Result<&str> {
    let content = content.trim();
    if content.is_empty() {
        return Err(invalid("comment_required", "comment is required"));
    }
    if text::length(content) > CONTENT_MOST {
        return Err(invalid("comment_too_long", "comment must be 2000 characters or less"));
    }
    Ok(content)
}

pub(super) async fn must_see(app: &App, event: i64, me: i64, message: &'static str) -> Result<Access> {
    let access = access(app, event, me).await?;
    if !access.sees {
        return Err(forbidden("event_hidden", message));
    }
    Ok(access)
}

pub(super) async fn must_be_admin(app: &App, event: i64, me: i64, message: &'static str) -> Result<()> {
    if !access(app, event, me).await?.admin {
        return Err(forbidden("community_admins_only", message));
    }
    Ok(())
}

#[derive(Deserialize)]
pub(super) struct Words {
    #[serde(default)]
    pub(super) content: String,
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
