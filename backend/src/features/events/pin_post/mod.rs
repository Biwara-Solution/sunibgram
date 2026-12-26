use super::event::event_not_found;
use crate::{
    app::App,
    features::posts::post::post_not_found,
    platform::{
        error::{Result, forbidden, invalid},
        http::{Me, Path},
    },
};
use axum::{Json, extract::State};
use serde_json::{Value, json};
use uuid::Uuid;

/// The pinned post of an event, after checking that the viewer is the organiser of an approved one.
async fn own_pin(app: &App, me: i64, id: Uuid) -> Result<Option<i64>> {
    let event = sqlx::query!("SELECT user_id, status, pinned_thread_id FROM events WHERE id = $1", id)
        .fetch_optional(&app.write)
        .await?
        .ok_or_else(event_not_found)?;
    if event.status != "approved" {
        return Err(invalid("event_not_approved", "event is not approved"));
    }
    if event.user_id != me {
        return Err(forbidden("not_your_event", "forbidden"));
    }
    Ok(event.pinned_thread_id)
}

/// Takes the place of the post that was pinned before.
pub(super) async fn pin(State(app): State<App>, me: Me, Path((id, thread)): Path<(Uuid, i64)>) -> Result<Json<Value>> {
    let pinned = own_pin(&app, me.id, id).await?;
    // A reply to a post of the event, and a repost of one, belong to it too.
    let belongs = sqlx::query_scalar!(
        r#"SELECT EXISTS (SELECT 1 FROM threads tagged WHERE tagged.event_id = $2 AND tagged.thread_id IN (
            t.thread_id, CASE WHEN t.type = 'REPOST' THEN t.original_thread_id END, t.root_id, t.parent_id)) AS "belongs!"
        FROM threads t WHERE t.thread_id = $1"#,
        thread,
        id
    )
    .fetch_optional(&app.write)
    .await?
    .ok_or_else(post_not_found)?;
    if !belongs {
        return Err(invalid("not_in_event", "thread does not belong to this event"));
    }
    if pinned == Some(thread) {
        return Err(invalid("already_pinned", "already pinned"));
    }
    // updated_at stays: it is the version that an admin approves.
    sqlx::query!("UPDATE events SET pinned_thread_id = $2 WHERE id = $1", id, thread).execute(&app.write).await?;
    Ok(Json(json!({ "message": "event thread pinned successfully" })))
}

pub(super) async fn unpin(
    State(app): State<App>,
    me: Me,
    Path((id, thread)): Path<(Uuid, i64)>,
) -> Result<Json<Value>> {
    own_pin(&app, me.id, id).await?;
    let gone =
        sqlx::query!("UPDATE events SET pinned_thread_id = NULL WHERE id = $1 AND pinned_thread_id = $2", id, thread)
            .execute(&app.write)
            .await?;
    if gone.rows_affected() == 0 {
        return Err(invalid("not_pinned", "not pinned"));
    }
    Ok(Json(json!({ "message": "event thread unpinned successfully" })))
}
