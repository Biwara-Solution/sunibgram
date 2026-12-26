use super::feed::own;
use crate::{
    app::App,
    platform::{
        error::Result,
        http::{Me, Path, done},
    },
};
use axum::{Json, extract::State};
use serde_json::Value;

pub(super) async fn delete(State(app): State<App>, me: Me, Path(id): Path<i64>) -> Result<Json<Value>> {
    own(&app, me.id, id).await?;
    sqlx::query!("DELETE FROM feeds WHERE feed_id = $1 AND user_id = $2", id, me.id).execute(&app.write).await?;
    done("feed deleted successfully")
}
