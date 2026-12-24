//! What people do with a post: like, save, repost, vote, share, pin. A repost stands for the post behind it.

use std::sync::LazyLock;

use axum::{
    Json, Router,
    extract::State,
    routing::{delete, get, post},
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::AssertSqlSafe;

use super::{
    POST, find, forget_numbers,
    list::{Filter, count},
    visible::{self, find_visible},
    write::{add_to, find_own},
};
use crate::{
    activity::{self, Kind},
    app::App,
    core::{
        db::{cursor, read_cursor},
        error::{Result, forbidden, invalid, not_found},
        http::{Cursor, Json as Body, Me, Path, Query},
    },
    people::{self, FollowView, stays},
};

pub fn routes() -> Router<App> {
    Router::new()
        .route("/threads/{id}/like", post(like))
        .route("/threads/{id}/unlike", delete(unlike))
        .route("/threads/{id}/bookmark", post(save))
        .route("/threads/{id}/unbookmark", delete(unsave))
        .route("/threads/{id}/repost", post(repost))
        .route("/threads/{id}/unrepost", delete(unrepost))
        .route("/threads/{id}/poll/vote", post(vote))
        .route("/threads/{id}/share/copy", post(copy_link))
        .route("/threads/{id}/pin", post(pin))
        .route("/threads/{id}/unpin", delete(unpin))
        .route("/threads/{id}/reactions", get(reactions))
}

fn done(message: &str) -> Result<Json<Value>> {
    Ok(Json(json!({ "message": message })))
}

/// The post behind a repost, or the post itself. It does not ask who may see it: taking back a like must
/// also work when the author made the account private.
async fn behind(app: &App, id: i64) -> Result<i64> {
    let post = find(app, id).await?;
    Ok(post.original_id.filter(|_| post.is_repost()).unwrap_or(id))
}

async fn like(State(app): State<App>, me: Me, Path(id): Path<i64>) -> Result<Json<Value>> {
    let post = find_visible(&app, me.id, id).await?;
    let mut change = app.write.begin().await?;
    let made =
        sqlx::query!("INSERT INTO likes (user_id, thread_id) VALUES ($1, $2) ON CONFLICT DO NOTHING", me.id, post.id)
            .execute(&mut *change)
            .await?;
    if made.rows_affected() > 0 {
        add_to(&mut change, "like_count", post.id, 1).await?;
        change.commit().await?;
        forget_numbers(&app, &[post.id]).await;
        activity::tell(&app, Kind::Like, me.id, post.id, [post.user_id]);
    }
    done("liked successfully")
}

async fn unlike(State(app): State<App>, me: Me, Path(id): Path<i64>) -> Result<Json<Value>> {
    let id = behind(&app, id).await?;
    let mut change = app.write.begin().await?;
    let ended = sqlx::query!("DELETE FROM likes WHERE user_id = $1 AND thread_id = $2", me.id, id)
        .execute(&mut *change)
        .await?;
    if ended.rows_affected() > 0 {
        add_to(&mut change, "like_count", id, -1).await?;
        change.commit().await?;
        forget_numbers(&app, &[id]).await;
    }
    done("unliked successfully")
}

/// Saved posts are private, so the author gets no notice.
async fn save(State(app): State<App>, me: Me, Path(id): Path<i64>) -> Result<Json<Value>> {
    let post = find_visible(&app, me.id, id).await?;
    let mut change = app.write.begin().await?;
    let made = sqlx::query!(
        "INSERT INTO bookmarks (user_id, thread_id) VALUES ($1, $2) ON CONFLICT DO NOTHING",
        me.id,
        post.id
    )
    .execute(&mut *change)
    .await?;
    if made.rows_affected() > 0 {
        add_to(&mut change, "bookmark_count", post.id, 1).await?;
        change.commit().await?;
        forget_numbers(&app, &[post.id]).await;
    }
    Ok(Json(json!({ "message": "bookmarked successfully", "bookmark_id": post.id })))
}

async fn unsave(State(app): State<App>, me: Me, Path(id): Path<i64>) -> Result<Json<Value>> {
    let id = behind(&app, id).await?;
    let mut change = app.write.begin().await?;
    let ended = sqlx::query!("DELETE FROM bookmarks WHERE user_id = $1 AND thread_id = $2", me.id, id)
        .execute(&mut *change)
        .await?;
    if ended.rows_affected() > 0 {
        add_to(&mut change, "bookmark_count", id, -1).await?;
        change.commit().await?;
        forget_numbers(&app, &[id]).await;
    }
    done("unbookmarked successfully")
}

async fn repost(State(app): State<App>, me: Me, Path(id): Path<i64>) -> Result<Json<Value>> {
    let post = find_visible(&app, me.id, id).await?;
    if post.user_id != me.id {
        if post.is_day_post() {
            return Err(invalid("day_post_of_other", "only the author can repost a 24-hour post"));
        }
        if people::tie(&app, me.id, post.user_id).await?.private {
            return Err(invalid("author_private", "posts from private accounts can't be reposted"));
        }
    }
    let mut change = app.write.begin().await?;
    let made = sqlx::query!(
        "INSERT INTO threads (user_id, type, content, original_thread_id, community_id) VALUES ($1, 'REPOST', '', $2, $3)
        ON CONFLICT (user_id, original_thread_id) WHERE type = 'REPOST' DO NOTHING",
        me.id,
        post.id,
        post.community_id
    )
    .execute(&mut *change)
    .await?;
    if made.rows_affected() > 0 {
        add_to(&mut change, "repost_count", post.id, 1).await?;
        change.commit().await?;
        forget_numbers(&app, &[post.id]).await;
        activity::tell(&app, Kind::Repost, me.id, post.id, [post.user_id]);
    }
    done("reposted successfully")
}

async fn unrepost(State(app): State<App>, me: Me, Path(id): Path<i64>) -> Result<Json<Value>> {
    let id = behind(&app, id).await?;
    let mut change = app.write.begin().await?;
    let ended = sqlx::query!(
        "DELETE FROM threads WHERE user_id = $1 AND type = 'REPOST' AND original_thread_id = $2",
        me.id,
        id
    )
    .execute(&mut *change)
    .await?;
    if ended.rows_affected() > 0 {
        add_to(&mut change, "repost_count", id, -1).await?;
        change.commit().await?;
        forget_numbers(&app, &[id]).await;
    }
    done("unreposted successfully")
}

#[derive(Deserialize)]
struct Vote {
    #[serde(default)]
    option_id: i64,
}

async fn vote(State(app): State<App>, me: Me, Path(id): Path<i64>, Body(vote): Body<Vote>) -> Result<Json<Value>> {
    if vote.option_id == 0 {
        return Err(invalid("bad_request", "option_id is required"));
    }
    let post = find_visible(&app, me.id, id).await?;
    if post.user_id == me.id {
        return Err(forbidden("own_poll", "forbidden: cannot vote on your own poll"));
    }
    let mut change = app.write.begin().await?;
    // One vote at a time per poll. Otherwise two quick changes both take the old choice away.
    let poll = sqlx::query!("SELECT poll_id, ends_at FROM thread_polls WHERE thread_id = $1 FOR UPDATE", post.id)
        .fetch_optional(&mut *change)
        .await?
        .ok_or_else(|| not_found("poll_not_found", "poll not found"))?;
    if poll.ends_at <= Utc::now() {
        return Err(invalid("poll_ended", "poll has ended"));
    }
    let of = sqlx::query_scalar!("SELECT poll_id FROM thread_poll_options WHERE option_id = $1", vote.option_id)
        .fetch_optional(&mut *change)
        .await?
        .ok_or_else(|| not_found("option_not_found", "option not found"))?;
    if of != poll.poll_id {
        return Err(invalid("bad_request", "option does not belong to poll"));
    }
    let before = sqlx::query_scalar!(
        "SELECT option_id FROM thread_poll_votes WHERE poll_id = $1 AND user_id = $2",
        poll.poll_id,
        me.id
    )
    .fetch_optional(&mut *change)
    .await?;
    if before != Some(vote.option_id) {
        sqlx::query!(
            "INSERT INTO thread_poll_votes (poll_id, user_id, option_id) VALUES ($1, $2, $3)
            ON CONFLICT (poll_id, user_id) DO UPDATE SET option_id = excluded.option_id",
            poll.poll_id,
            me.id,
            vote.option_id
        )
        .execute(&mut *change)
        .await?;
        sqlx::query!(
            "UPDATE thread_poll_options SET vote_count = GREATEST(vote_count + CASE WHEN option_id = $2 THEN 1 ELSE -1 END, 0)
            WHERE poll_id = $1 AND (option_id = $2 OR option_id = $3)",
            poll.poll_id,
            vote.option_id,
            before
        )
        .execute(&mut *change)
        .await?;
        if before.is_none() {
            sqlx::query!("UPDATE thread_polls SET total_votes = total_votes + 1 WHERE poll_id = $1", poll.poll_id)
                .execute(&mut *change)
                .await?;
        }
        change.commit().await?;
        forget_numbers(&app, &[post.id]).await;
    }
    done("vote cast successfully")
}

async fn copy_link(State(app): State<App>, me: Me, Path(id): Path<i64>) -> Result<Json<Value>> {
    let post = find_visible(&app, me.id, id).await?;
    let shares = sqlx::query_scalar!(
        "UPDATE threads SET share_count = share_count + 1 WHERE thread_id = $1 RETURNING share_count",
        post.id
    )
    .fetch_optional(&app.write)
    .await?
    .ok_or_else(super::post_not_found)?;
    forget_numbers(&app, &[post.id]).await;
    Ok(Json(json!({ "message": "share recorded successfully", "share_count": shares })))
}

async fn pin(State(app): State<App>, me: Me, Path(id): Path<i64>) -> Result<Json<Value>> {
    let own = find_own(&app, me.id, id).await?;
    if own.kind != POST || own.is_day_post() {
        return Err(invalid("cannot_pin", "only a post that stays can be pinned"));
    }
    sqlx::query!("UPDATE users SET pinned_thread_id = $2 WHERE user_id = $1", me.id, id).execute(&app.write).await?;
    done("pinned successfully")
}

async fn unpin(State(app): State<App>, me: Me, Path(id): Path<i64>) -> Result<Json<Value>> {
    sqlx::query!("UPDATE users SET pinned_thread_id = NULL WHERE user_id = $1 AND pinned_thread_id = $2", me.id, id)
        .execute(&app.write)
        .await?;
    done("unpinned successfully")
}

#[derive(Deserialize)]
struct WhichReactions {
    #[serde(default)]
    kind: String,
}

#[derive(Serialize)]
struct Reactions {
    data: Vec<Reaction>,
    meta: ReactionsMeta,
}

#[derive(Serialize)]
struct Reaction {
    #[serde(flatten)]
    person: FollowView,
    liked: bool,
    reposted: bool,
}

#[derive(Serialize)]
struct ReactionsMeta {
    #[serde(skip_serializing_if = "Option::is_none")]
    next_cursor: Option<String>,
    /// Only on the first page.
    #[serde(skip_serializing_if = "Option::is_none")]
    quotes: Option<i64>,
}

/// Who liked or reposted a post, newest first. `?kind=likes|reposts`, or both without it.
async fn reactions(
    State(app): State<App>,
    me: Me,
    Path(id): Path<i64>,
    Query(which): Query<WhichReactions>,
    Query(at): Query<Cursor>,
) -> Result<Json<Reactions>> {
    // A private account shows only to its followers, and to the author, who got a notice about it.
    static WHO: LazyLock<String> = LazyLock::new(|| {
        format!(
            "SELECT who.user_id, bool_or(who.liked) AS liked, bool_or(NOT who.liked) AS reposted, max(who.created_at) AS at
            FROM (
                SELECT user_id, created_at, true AS liked FROM likes WHERE thread_id = $2 AND $3 <> 'reposts'
                UNION ALL
                SELECT user_id, created_at, false FROM threads
                    WHERE original_thread_id = $2 AND type = 'REPOST' AND $3 <> 'likes'
            ) who
            WHERE {}
                OR EXISTS (SELECT 1 FROM threads t WHERE t.thread_id = $2 AND t.user_id = $1)
                AND NOT EXISTS (SELECT 1 FROM user_blocks b
                    WHERE (b.blocker_id, b.blocked_id) IN (($1, who.user_id), (who.user_id, $1)))
                AND {}
            GROUP BY who.user_id
            HAVING $4::timestamptz IS NULL OR (max(who.created_at), who.user_id) < ($4, $5)
            ORDER BY max(who.created_at) DESC, who.user_id DESC LIMIT $6",
            visible::author("who"),
            stays("who.user_id")
        )
    });
    let post = find_visible(&app, me.id, id).await?;
    if post.is_day_post() && post.user_id != me.id {
        return Err(forbidden("day_post_of_other", "forbidden"));
    }
    let after = if at.is_first() { None } else { Some(read_cursor(at.at())?) };
    let rows: Vec<(i64, bool, bool, DateTime<Utc>)> = sqlx::query_as(AssertSqlSafe(WHO.as_str()))
        .bind(me.id)
        .bind(post.id)
        .bind(&which.kind)
        .bind(after.map(|(time, _)| time))
        .bind(after.map_or(0, |(_, person)| person))
        .bind(at.limit() as i64)
        .fetch_all(&app.read)
        .await?;
    let next_cursor = rows.last().filter(|_| rows.len() == at.limit()).map(|last| cursor(last.3, last.0));
    let quotes = if at.is_first() {
        Some(count(&app, me.id, &Filter { quote_of: Some(post.id), ..Filter::default() }).await?)
    } else {
        None
    };
    let ids: Vec<i64> = rows.iter().map(|row| row.0).collect();
    let data = people::views_with_follow(&app, me.id, &ids).await?.into_iter().filter_map(|person| {
        let (_, liked, reposted, _) = *rows.iter().find(|row| row.0 == person.person.user_id)?;
        Some(Reaction { person, liked, reposted })
    });
    Ok(Json(Reactions { data: data.collect(), meta: ReactionsMeta { next_cursor, quotes } }))
}
