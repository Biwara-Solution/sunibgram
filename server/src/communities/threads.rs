//! The posts of a community, the post that its admins pin, and the communities that a person keeps on top
//! of their own list.

use axum::{
    Json, Router,
    extract::State,
    middleware::from_fn_with_state,
    response::Response,
    routing::{delete, get, post},
};
use serde::Deserialize;
use serde_json::{Value, json};

use super::{changed_for, community_not_found, require_admin};
use crate::{
    app::App,
    core::{
        error::{Result, invalid},
        http::{Cursor, Form, Me, Path, Query, once},
    },
    posts::{
        self,
        list::{self, Filter, Sort},
        view::{self, Answer, MediaItem},
        write,
    },
};

/// How many communities a person can keep on top.
const PINS_MOST: i64 = 3;

pub fn routes(app: &App) -> Router<App> {
    Router::new()
        .route(
            "/communities/{id}/threads",
            get(threads).merge(post(new_post).layer(from_fn_with_state(app.clone(), once))),
        )
        .route("/communities/{id}/threads/media", get(media))
        .route("/communities/{id}/threads/{thread}", delete(take_out))
        .route("/communities/{id}/threads/{thread}/pin", post(pin_post))
        .route("/communities/{id}/threads/{thread}/unpin", delete(unpin_post))
        .route("/communities/{id}/pin", post(keep_on_top))
        .route("/communities/{id}/unpin", delete(take_off_top))
}

fn done(message: &str) -> Result<Json<Value>> {
    Ok(Json(json!({ "message": message })))
}

async fn new_post(State(app): State<App>, me: Me, Path(id): Path<i64>, form: Form) -> Result<Response> {
    write::create(&app, me.id, form, Some(id)).await
}

#[derive(Deserialize)]
struct Order {
    sort: Option<String>,
}

async fn threads(
    State(app): State<App>,
    me: Me,
    Path(id): Path<i64>,
    Query(order): Query<Order>,
    Query(at): Query<Cursor>,
) -> Result<Json<Answer>> {
    let sort = match order.sort.as_deref() {
        None | Some("" | "latest") => Sort::Recent,
        Some("top") => Sort::Top,
        Some("likes") => Sort::Likes,
        Some(_) => return Err(invalid("bad_request", "invalid sort; allowed: top, latest, likes")),
    };
    list::may_read_community(&app, me.id, id).await?;
    let filter = Filter { community: Some(id), sort, ..Filter::default() };
    let mut page = list::list(&app, me.id, filter, at.at(), at.limit()).await?;
    let pinned = sqlx::query_scalar!("SELECT pinned_thread_id FROM communities WHERE community_id = $1", id)
        .fetch_optional(&app.read)
        .await?
        .flatten();
    let shows_pin = view::pin_first(&app, me.id, &mut page, pinned, at.is_first()).await;
    let mut answer = view::page(&app, me.id, page).await?;
    if shows_pin && let Some(first) = answer.data.first_mut() {
        first.pinned_by_admin = Some(true);
    }
    Ok(Json(answer))
}

async fn media(
    State(app): State<App>,
    me: Me,
    Path(id): Path<i64>,
    Query(at): Query<Cursor>,
) -> Result<Json<Answer<MediaItem>>> {
    list::may_read_community(&app, me.id, id).await?;
    let filter = Filter { community: Some(id), has_media: true, ..Filter::default() };
    Ok(Json(view::media_page(&app, list::list(&app, me.id, filter, at.at(), at.limit()).await?)))
}

async fn take_out(State(app): State<App>, me: Me, Path((id, thread)): Path<(i64, i64)>) -> Result<Json<Value>> {
    require_admin(&mut *app.write.acquire().await?, id, me.id).await?;
    write::remove_from_community(&app, id, thread).await?;
    done("thread removed from community successfully")
}

async fn pin_post(State(app): State<App>, me: Me, Path((id, thread)): Path<(i64, i64)>) -> Result<Json<Value>> {
    require_admin(&mut *app.write.acquire().await?, id, me.id).await?;
    if posts::find(&app, thread).await?.community_id != Some(id) {
        return Err(invalid("not_in_community", "thread does not belong to this community"));
    }
    let pinned = sqlx::query!(
        "UPDATE communities SET pinned_thread_id = $2
        WHERE community_id = $1 AND pinned_thread_id IS DISTINCT FROM $2",
        id,
        thread
    )
    .execute(&app.write)
    .await?;
    if pinned.rows_affected() == 0 {
        return Err(invalid("already_pinned", "already pinned"));
    }
    done("thread pinned successfully")
}

async fn unpin_post(State(app): State<App>, me: Me, Path((id, thread)): Path<(i64, i64)>) -> Result<Json<Value>> {
    require_admin(&mut *app.write.acquire().await?, id, me.id).await?;
    let ended = sqlx::query!(
        "UPDATE communities SET pinned_thread_id = NULL WHERE community_id = $1 AND pinned_thread_id = $2",
        id,
        thread
    )
    .execute(&app.write)
    .await?;
    if ended.rows_affected() == 0 {
        return Err(invalid("not_pinned", "not pinned"));
    }
    done("thread unpinned successfully")
}

async fn keep_on_top(State(app): State<App>, me: Me, Path(id): Path<i64>) -> Result<Json<Value>> {
    let mut change = app.write.begin().await?;
    // Two pins of one person wait for each other, so there are never more than the most.
    sqlx::query!("SELECT pg_advisory_xact_lock(hashtextextended('community_pins', $1))", me.id)
        .execute(&mut *change)
        .await?;
    let found = sqlx::query!(
        r#"SELECT c.visibility = 'PUBLIC' OR EXISTS (SELECT 1 FROM community_members m
                WHERE m.community_id = c.community_id AND m.user_id = $2) AS "open!",
            EXISTS (SELECT 1 FROM user_community_pins p
                WHERE p.community_id = c.community_id AND p.user_id = $2) AS "pinned!",
            (SELECT count(*) FROM user_community_pins p WHERE p.user_id = $2) AS "pins!"
        FROM communities c WHERE c.community_id = $1"#,
        id,
        me.id
    )
    .fetch_optional(&mut *change)
    .await?
    .ok_or_else(community_not_found)?;
    if !found.open {
        return Err(invalid("members_only", "you must be a member to pin this community"));
    }
    if found.pinned {
        return Err(invalid("already_pinned", "already pinned"));
    }
    if found.pins >= PINS_MOST {
        return Err(invalid("too_many_pins", "maximum of 3 pinned communities reached"));
    }
    sqlx::query!("INSERT INTO user_community_pins (user_id, community_id) VALUES ($1, $2)", me.id, id)
        .execute(&mut *change)
        .await?;
    change.commit().await?;
    changed_for(&app, me.id).await;
    done("community pinned successfully")
}

async fn take_off_top(State(app): State<App>, me: Me, Path(id): Path<i64>) -> Result<Json<Value>> {
    let ended = sqlx::query!("DELETE FROM user_community_pins WHERE user_id = $1 AND community_id = $2", me.id, id)
        .execute(&app.write)
        .await?;
    if ended.rows_affected() == 0 {
        return Err(invalid("not_pinned", "not pinned"));
    }
    changed_for(&app, me.id).await;
    done("community unpinned successfully")
}
