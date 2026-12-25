use super::{
    post::{add_to, behind, forget, hold},
    visible::find_visible,
};
use crate::{
    app::App,
    features::{
        activity::{self, kind::Kind},
        people,
    },
    platform::{
        error::{Result, invalid},
        http::{Me, Path, done},
    },
};
use axum::{Json, extract::State};
use serde_json::Value;

pub(super) async fn repost(State(app): State<App>, me: Me, Path(id): Path<i64>) -> Result<Json<Value>> {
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
    hold(&mut change, post.id).await?;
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
        forget(&app, &[post.id]).await;
        activity::tell(&app, Kind::Repost, me.id, post.id, [post.user_id]);
    }
    done("reposted successfully")
}

pub(super) async fn unrepost(State(app): State<App>, me: Me, Path(id): Path<i64>) -> Result<Json<Value>> {
    let id = behind(&app, id).await?;
    let mut change = app.write.begin().await?;
    hold(&mut change, id).await?;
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
        forget(&app, &[id]).await;
    }
    done("unreposted successfully")
}
