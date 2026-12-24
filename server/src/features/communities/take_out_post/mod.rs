use super::community::require_admin;
use crate::{
    app::App,
    features::posts::delete_post,
    platform::{
        error::Result,
        http::{Me, Path, done},
    },
};
use axum::{Json, extract::State};
use serde_json::Value;

pub(super) async fn take_out(
    State(app): State<App>,
    me: Me,
    Path((id, thread)): Path<(i64, i64)>,
) -> Result<Json<Value>> {
    require_admin(&mut *app.write.acquire().await?, id, me.id).await?;
    delete_post::remove_from_community(&app, id, thread).await?;
    done("thread removed from community successfully")
}
