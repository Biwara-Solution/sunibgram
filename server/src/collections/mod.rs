//! Folders for saved posts. A post in a folder is always saved too: taking it out of Saved takes it out
//! of every folder.

use axum::{
    Json, Router,
    extract::State,
    http::StatusCode,
    routing::{delete, get},
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::{
    app::App,
    core::{
        error::{Error, Result, forbidden, internal, invalid, not_found, refused_by},
        http::{Cursor, Json as Body, Me, Path, Query},
        text,
    },
    posts::{
        forget_numbers,
        list::{self, Filter},
        view::Answer,
        visible::find_visible,
        write::add_to,
    },
};

const MOST: i64 = 50;
const NAME_MOST: usize = 50;
const DESCRIPTION_MOST: usize = 200;

pub fn routes() -> Router<App> {
    Router::new()
        .route("/bookmark-collections", get(mine).post(create))
        .route("/bookmark-collections/{id}", get(one).patch(change).delete(remove))
        .route("/bookmark-collections/{id}/threads", get(posts).post(add_post))
        .route("/bookmark-collections/{id}/threads/{thread}", delete(remove_post))
}

// Rules -----------------------------------------------------------------------------------------

#[derive(Deserialize)]
struct Sent {
    #[serde(default)]
    name: String,
    description: Option<String>,
}

impl Sent {
    /// The name without the spaces around it.
    fn checked(&self) -> Result<&str> {
        let name = self.name.trim();
        if name.is_empty() {
            return Err(invalid("name_required", "name is required"));
        }
        if text::length(name) > NAME_MOST {
            return Err(invalid("name_too_long", "name too long"));
        }
        if self.description.as_deref().is_some_and(|words| text::length(words) > DESCRIPTION_MOST) {
            return Err(invalid("description_too_long", "description too long"));
        }
        Ok(name)
    }
}

fn collection_not_found() -> Error {
    not_found("collection_not_found", "collection not found")
}

fn name_refused(error: sqlx::Error) -> Error {
    match refused_by(&error) {
        Some("bookmark_collections_user_id_name_key") => {
            invalid("collection_name_taken", "collection name already exists")
        }
        _ => internal(error),
    }
}

async fn own(app: &App, me: i64, id: i64) -> Result<()> {
    let owner = sqlx::query_scalar!("SELECT user_id FROM bookmark_collections WHERE id = $1", id)
        .fetch_optional(&app.write)
        .await?
        .ok_or_else(collection_not_found)?;
    if owner != me {
        return Err(forbidden("not_your_collection", "forbidden"));
    }
    Ok(())
}

// Reading ---------------------------------------------------------------------------------------

#[derive(Serialize)]
struct Collection {
    id: i64,
    name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    description: Option<String>,
    item_count: i64,
    /// For the post that the list was asked about.
    has_post: bool,
}

/// The collections of a person, newest first, or with `only` that one.
async fn read(app: &App, me: i64, post: i64, only: Option<i64>) -> Result<Vec<Collection>> {
    Ok(sqlx::query_as!(
        Collection,
        r#"SELECT c.id, c.name, NULLIF(c.description, '') AS description,
            (SELECT count(*) FROM bookmark_collection_items i WHERE i.collection_id = c.id) AS "item_count!",
            EXISTS (SELECT 1 FROM bookmark_collection_items i
                WHERE i.collection_id = c.id AND i.thread_id = $2) AS "has_post!"
        FROM bookmark_collections c WHERE c.user_id = $1 AND ($3::bigint IS NULL OR c.id = $3)
        ORDER BY c.created_at DESC, c.id DESC LIMIT $4"#,
        me,
        post,
        only,
        MOST
    )
    .fetch_all(&app.write)
    .await?)
}

#[derive(Deserialize)]
struct About {
    post_id: Option<String>,
}

async fn mine(State(app): State<App>, me: Me, Query(about): Query<About>) -> Result<Json<Value>> {
    let post = about.post_id.and_then(|id| id.parse().ok()).unwrap_or(0);
    let collections = read(&app, me.id, post, None).await?;
    let saved = sqlx::query_scalar!(r#"SELECT count(*) AS "saved!" FROM bookmarks WHERE user_id = $1"#, me.id)
        .fetch_one(&app.write)
        .await?;
    Ok(Json(json!({ "data": collections, "saved_count": saved })))
}

async fn one(State(app): State<App>, me: Me, Path(id): Path<i64>) -> Result<Json<Collection>> {
    own(&app, me.id, id).await?;
    Ok(Json(read(&app, me.id, 0, Some(id)).await?.pop().ok_or_else(collection_not_found)?))
}

async fn posts(State(app): State<App>, me: Me, Path(id): Path<i64>, Query(at): Query<Cursor>) -> Result<Json<Answer>> {
    own(&app, me.id, id).await?;
    list::answer(&app, me.id, Filter { collection: Some(id), ..Filter::default() }, &at).await
}

// Changing --------------------------------------------------------------------------------------

async fn create(State(app): State<App>, me: Me, Body(sent): Body<Sent>) -> Result<(StatusCode, Json<Value>)> {
    let name = sent.checked()?;
    let mut change = app.write.begin().await?;
    // Locks the person, so two requests at once cannot both take the last place.
    sqlx::query!("SELECT user_id FROM users WHERE user_id = $1 FOR NO KEY UPDATE", me.id)
        .fetch_optional(&mut *change)
        .await?;
    let count =
        sqlx::query_scalar!(r#"SELECT count(*) AS "count!" FROM bookmark_collections WHERE user_id = $1"#, me.id)
            .fetch_one(&mut *change)
            .await?;
    if count >= MOST {
        return Err(invalid("collection_limit", "collection limit reached"));
    }
    let id = sqlx::query_scalar!(
        "INSERT INTO bookmark_collections (user_id, name, description) VALUES ($1, $2, $3) RETURNING id",
        me.id,
        name,
        sent.description.as_deref().unwrap_or_default()
    )
    .fetch_one(&mut *change)
    .await
    .map_err(name_refused)?;
    change.commit().await?;
    Ok((StatusCode::CREATED, Json(json!({ "collection_id": id }))))
}

fn done(message: &str) -> Result<Json<Value>> {
    Ok(Json(json!({ "message": message })))
}

async fn change(State(app): State<App>, me: Me, Path(id): Path<i64>, Body(sent): Body<Sent>) -> Result<Json<Value>> {
    own(&app, me.id, id).await?;
    let name = sent.checked()?;
    sqlx::query!(
        "UPDATE bookmark_collections SET name = $3, description = $4, updated_at = now()
        WHERE id = $1 AND user_id = $2",
        id,
        me.id,
        name,
        sent.description.as_deref().unwrap_or_default()
    )
    .execute(&app.write)
    .await
    .map_err(name_refused)?;
    done("collection updated successfully")
}

async fn remove(State(app): State<App>, me: Me, Path(id): Path<i64>) -> Result<Json<Value>> {
    own(&app, me.id, id).await?;
    sqlx::query!("DELETE FROM bookmark_collections WHERE id = $1 AND user_id = $2", id, me.id)
        .execute(&app.write)
        .await?;
    done("collection deleted successfully")
}

#[derive(Deserialize)]
struct Post {
    #[serde(default)]
    thread_id: i64,
}

/// Also saves the post when it was not saved yet.
async fn add_post(State(app): State<App>, me: Me, Path(id): Path<i64>, Body(sent): Body<Post>) -> Result<Json<Value>> {
    if sent.thread_id == 0 {
        return Err(invalid("bad_request", "thread_id is required"));
    }
    own(&app, me.id, id).await?;
    let post = find_visible(&app, me.id, sent.thread_id).await?;
    let mut change = app.write.begin().await?;
    let saved = sqlx::query!(
        "INSERT INTO bookmarks (user_id, thread_id) VALUES ($1, $2) ON CONFLICT DO NOTHING",
        me.id,
        post.id
    )
    .execute(&mut *change)
    .await?;
    sqlx::query!(
        "INSERT INTO bookmark_collection_items (collection_id, user_id, thread_id) VALUES ($1, $2, $3)
        ON CONFLICT DO NOTHING",
        id,
        me.id,
        post.id
    )
    .execute(&mut *change)
    .await?;
    if saved.rows_affected() > 0 {
        add_to(&mut change, "bookmark_count", post.id, 1).await?;
    }
    change.commit().await?;
    if saved.rows_affected() > 0 {
        forget_numbers(&app, &[post.id]).await;
    }
    done("thread added to collection successfully")
}

async fn remove_post(State(app): State<App>, me: Me, Path((id, post)): Path<(i64, i64)>) -> Result<Json<Value>> {
    own(&app, me.id, id).await?;
    sqlx::query!(
        "DELETE FROM bookmark_collection_items WHERE collection_id = $1 AND user_id = $2 AND thread_id = $3",
        id,
        me.id,
        post
    )
    .execute(&app.write)
    .await?;
    done("thread removed from collection successfully")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_collection_needs_a_short_name() {
        let sent = |name: &str, words: usize| Sent { name: name.into(), description: Some("a".repeat(words)) };
        assert_eq!(sent(" Study ", 200).checked().unwrap(), "Study");
        assert!(sent(" ", 0).checked().is_err() && sent(&"a".repeat(51), 0).checked().is_err());
        assert!(sent("Study", 201).checked().is_err());
    }
}
