use super::{
    post::{add_to, behind, forget, hold},
    visible::find_visible,
};
use crate::{
    app::App,
    features::activity::{self, kind::Kind},
    platform::{
        error::Result,
        http::{Me, Path, done},
    },
};
use axum::{Json, extract::State};
use serde_json::Value;

pub(super) async fn like(State(app): State<App>, me: Me, Path(id): Path<i64>) -> Result<Json<Value>> {
    let post = find_visible(&app, me.id, id).await?;
    let mut change = app.write.begin().await?;
    hold(&mut change, post.id).await?;
    let made =
        sqlx::query!("INSERT INTO likes (user_id, thread_id) VALUES ($1, $2) ON CONFLICT DO NOTHING", me.id, post.id)
            .execute(&mut *change)
            .await?;
    if made.rows_affected() > 0 {
        add_to(&mut change, "like_count", post.id, 1).await?;
        change.commit().await?;
        forget(&app, &[post.id]).await;
        activity::tell(&app, Kind::Like, me.id, post.id, [post.user_id]);
    }
    done("liked successfully")
}

pub(super) async fn unlike(State(app): State<App>, me: Me, Path(id): Path<i64>) -> Result<Json<Value>> {
    let id = behind(&app, id).await?;
    let mut change = app.write.begin().await?;
    hold(&mut change, id).await?;
    let ended = sqlx::query!("DELETE FROM likes WHERE user_id = $1 AND thread_id = $2", me.id, id)
        .execute(&mut *change)
        .await?;
    if ended.rows_affected() > 0 {
        add_to(&mut change, "like_count", id, -1).await?;
        change.commit().await?;
        forget(&app, &[id]).await;
    }
    done("unliked successfully")
}
