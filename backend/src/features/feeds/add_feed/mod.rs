use super::{feed::find, save_feed::check_room};
use crate::{
    app::App,
    platform::{
        error::Result,
        http::{Me, Path, done},
    },
};
use axum::{Json, extract::State};
use serde_json::Value;

pub(super) async fn add(State(app): State<App>, me: Me, Path(id): Path<i64>) -> Result<Json<Value>> {
    let feed = find(&app, me.id, id).await?;
    if feed.owner_id != me.id && !feed.added {
        let mut change = app.write.begin().await?;
        check_room(&mut change, me.id).await?;
        sqlx::query!("INSERT INTO feed_followers (user_id, feed_id) VALUES ($1, $2) ON CONFLICT DO NOTHING", me.id, id)
            .execute(&mut *change)
            .await?;
        change.commit().await?;
    }
    done("feed added successfully")
}

/// Also works when the owner made the feed private again.
pub(super) async fn remove(State(app): State<App>, me: Me, Path(id): Path<i64>) -> Result<Json<Value>> {
    sqlx::query!("DELETE FROM feed_followers WHERE user_id = $1 AND feed_id = $2", me.id, id)
        .execute(&app.write)
        .await?;
    done("feed removed successfully")
}
