use super::room::{check_owner, take_out};
use crate::{
    app::App,
    platform::{
        error::{Result, forbidden},
        http::{Me, Path, done},
    },
};
use axum::{Json, extract::State};
use serde_json::Value;

pub(super) async fn remove_member(
    State(app): State<App>,
    me: Me,
    Path((room, person)): Path<(i64, i64)>,
) -> Result<Json<Value>> {
    let seat = check_owner(&app, me.id, room).await?;
    if !seat.group || person == me.id {
        return Err(forbidden("not_owner", "forbidden"));
    }
    take_out(&app, room, person).await?;
    done("member removed successfully")
}
