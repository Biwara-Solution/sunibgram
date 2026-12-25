use super::{room::group_seat, seat::blocked};
use crate::{
    app::App,
    features::people::{self, privacy::stays},
    platform::{
        error::Result,
        http::{Me, Path},
    },
};
use axum::{Json, extract::State};
use serde::Serialize;
use serde_json::{Value, json};
use sqlx::AssertSqlSafe;

#[derive(Serialize)]
struct Member {
    user_id: i64,
    username: String,
    name: String,
    faculty_name: String,
    avatar_url: String,
}

pub(super) async fn group_members(State(app): State<App>, me: Me, Path(room): Path<i64>) -> Result<Json<Value>> {
    group_seat(&app, me.id, room).await?;
    let sql = format!(
        "SELECT m.user_id FROM chat_room_members m
        WHERE m.room_id = $2 AND {} AND NOT {} ORDER BY m.joined_at, m.user_id",
        stays("m.user_id"),
        blocked("m.user_id")
    );
    let ids: Vec<i64> = sqlx::query_scalar(AssertSqlSafe(sql)).bind(me.id).bind(room).fetch_all(&app.read).await?;
    let data: Vec<Member> = people::views(&app, &ids)
        .await?
        .into_iter()
        .map(|person| Member {
            user_id: person.user_id,
            username: person.username,
            name: person.name,
            faculty_name: person.faculty_name,
            avatar_url: person.avatar_url,
        })
        .collect();
    Ok(Json(json!({ "data": data })))
}
