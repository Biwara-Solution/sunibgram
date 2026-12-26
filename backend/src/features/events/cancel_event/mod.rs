use super::event::event_not_found;
use crate::{
    app::App,
    features::{
        activity::{self, kind::Kind},
        posts,
    },
    platform::{
        error::{Result, forbidden},
        http::{ClientIp, Me, Path},
    },
};
use axum::{Json, extract::State};
use chrono::Utc;
use serde_json::{Value, json};
use uuid::Uuid;

/// The organiser's own open event with people who go is cancelled and stays for them. Every other one is
/// gone.
pub(super) async fn remove(State(app): State<App>, me: Me, ip: ClientIp, Path(id): Path<Uuid>) -> Result<Json<Value>> {
    // Before the delete, because afterwards they cannot be found.
    let shown = posts::newest_of_event(&app, id).await?;
    let mut change = app.write.begin().await?;
    let event = sqlx::query!(
        "SELECT user_id, title, status, end_time, participant_count FROM events WHERE id = $1 FOR UPDATE",
        id
    )
    .fetch_optional(&mut *change)
    .await?
    .ok_or_else(event_not_found)?;
    if event.user_id != me.id && !me.is_admin() {
        return Err(forbidden("not_your_event", "forbidden"));
    }
    let cancel = event.user_id == me.id
        && event.status == "approved"
        && event.end_time >= Utc::now()
        && event.participant_count > 0;
    let notices = if cancel {
        sqlx::query!("UPDATE events SET status = 'cancelled', updated_at = now() WHERE id = $1", id)
            .execute(&mut *change)
            .await?;
        Some(activity::save_about_event(&mut change, Kind::EventCancelled, id).await?)
    } else {
        sqlx::query!("DELETE FROM events WHERE id = $1", id).execute(&mut *change).await?;
        None
    };
    sqlx::query!("INSERT INTO deletions (kind, name, actor_user_id) VALUES ('event', $1, $2)", event.title, me.id)
        .execute(&mut *change)
        .await?;
    change.commit().await?;
    match notices {
        Some(notices) => notices.announce(&app).await,
        None => posts::forget(&app, &shown).await,
    }
    tracing::info!("AUDIT event_delete user_id={} event_id={id} ip={}", me.id, ip.0);
    Ok(Json(json!({ "message": "event deleted successfully" })))
}
