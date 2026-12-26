use super::event::find;
use crate::{
    app::App,
    platform::{
        error::{Result, invalid},
        http::{Me, Path},
    },
};
use axum::{Json, extract::State};
use chrono::Utc;
use serde_json::{Value, json};
use uuid::Uuid;

pub(super) async fn join(State(app): State<App>, me: Me, Path(id): Path<Uuid>) -> Result<Json<Value>> {
    let event = find(&app.write, me.id, false, id).await?;
    if event.status != "approved" {
        return Err(invalid("event_not_open", "event is not open"));
    }
    if event.end_time < Utc::now() {
        return Err(invalid("event_over", "event has already ended"));
    }
    // One statement, so the count moves only with a row that was really made. The event is asked again in it,
    // because it can be cancelled in between.
    sqlx::query!(
        "WITH made AS (
            INSERT INTO event_participants (user_id, event_id)
            SELECT $1, id FROM events WHERE id = $2 AND status = 'approved' FOR NO KEY UPDATE
            ON CONFLICT DO NOTHING RETURNING event_id
        )
        UPDATE events SET participant_count = participant_count + 1 WHERE id IN (SELECT event_id FROM made)",
        me.id,
        id
    )
    .execute(&app.write)
    .await?;
    Ok(Json(json!({ "message": "joined event successfully" })))
}

pub(super) async fn leave(State(app): State<App>, me: Me, Path(id): Path<Uuid>) -> Result<Json<Value>> {
    sqlx::query!(
        "WITH gone AS (DELETE FROM event_participants WHERE user_id = $1 AND event_id = $2 RETURNING event_id)
        UPDATE events SET participant_count = GREATEST(participant_count - 1, 0)
        WHERE id IN (SELECT event_id FROM gone)",
        me.id,
        id
    )
    .execute(&app.write)
    .await?;
    Ok(Json(json!({ "message": "left event successfully" })))
}
