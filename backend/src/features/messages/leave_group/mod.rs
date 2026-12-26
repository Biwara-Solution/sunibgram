use super::room::{group_seat, take_out};
use crate::{
    app::App,
    platform::{
        error::Result,
        http::{Me, Path, done},
    },
};
use axum::{Json, extract::State};
use serde_json::Value;

pub(super) async fn leave(State(app): State<App>, me: Me, Path(room): Path<i64>) -> Result<Json<Value>> {
    group_seat(&app, me.id, room).await?;
    take_out(&app, room, me.id).await?;
    done("left group successfully")
}
