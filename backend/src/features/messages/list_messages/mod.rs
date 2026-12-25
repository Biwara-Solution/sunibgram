use super::{
    seat::seat,
    view::{answers, stored},
};
use crate::{
    app::App,
    features::people::privacy::stays,
    platform::{
        db::invalid_cursor,
        error::Result,
        http::{Cursor, Me, Path, Query},
        text,
    },
};
use axum::{Json, extract::State};
use chrono::{DateTime, Utc};
use serde_json::{Value, json};
use sqlx::AssertSqlSafe;

/// The newest message that every member has read, and when someone else last read.
pub(super) async fn read_up_to(app: &App, viewer: i64, room: i64) -> Result<(i64, Option<DateTime<Utc>>)> {
    let sql = format!(
        "SELECT COALESCE(min(m.last_read_chat_id), 0) AS up_to, max(m.last_read_at) FILTER (WHERE m.user_id <> $2) AS at
        FROM chat_room_members m WHERE m.room_id = $1 AND {}",
        stays("m.user_id")
    );
    Ok(sqlx::query_as(AssertSqlSafe(sql)).bind(room).bind(viewer).fetch_one(&app.write).await?)
}

pub(super) async fn page(
    State(app): State<App>,
    me: Me,
    Path(room): Path<i64>,
    Query(at): Query<Cursor>,
) -> Result<Json<Value>> {
    let seat = seat(&app, me.id, room).await?;
    let before = if at.is_first() {
        i64::MAX
    } else {
        at.at().parse::<i64>().ok().filter(|before| *before >= 0).ok_or_else(invalid_cursor)?
    };
    let mut rows = stored(&app.read, room, before, at.limit() as i64 + 1).await?;
    let more = rows.len() > at.limit();
    rows.truncate(at.limit());
    let mut meta = json!({});
    if let Some(last) = rows.last().filter(|_| more) {
        meta["next_cursor"] = last.chat_id.to_string().into();
    }
    let (up_to, read_at) = read_up_to(&app, me.id, room).await?;
    meta["read_up_to"] = up_to.into();
    if let Some(read_at) = read_at {
        meta["read_at"] = text::time(read_at).into();
    }
    Ok(Json(json!({ "data": answers(&app, me.id, &seat.key, rows).await?, "meta": meta })))
}
