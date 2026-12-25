use super::{room::check_owner, seat::members};
use crate::{
    app::App,
    platform::{
        error::Result,
        http::{Me, Path, done},
    },
};
use axum::{Json, extract::State};
use serde_json::{Value, json};

pub(super) async fn delete_group(State(app): State<App>, me: Me, Path(room): Path<i64>) -> Result<Json<Value>> {
    check_owner(&app, me.id, room).await?.a_group()?;
    let people = members(&app, room).await?;
    // The database removes the messages, files and members of the room with it.
    sqlx::query!("DELETE FROM chat_rooms WHERE room_id = $1 AND type = 'group'", room).execute(&app.write).await?;
    app.live.send(&people, "room:removed", json!({ "room_id": room })).await;
    done("group deleted successfully")
}
