use crate::{app::App, platform::error::Result};
use axum::{Json, extract::State};
use serde::Serialize;

#[derive(Serialize)]
pub(super) struct Overview {
    open_reports: i64,
    pending_events: i64,
    open_feedback: i64,
    accounts: i64,
    communities: i64,
    upcoming_events: i64,
}

pub(super) async fn overview(State(app): State<App>) -> Result<Json<Overview>> {
    let overview = sqlx::query_as!(
        Overview,
        r#"SELECT
            (SELECT count(*) FROM reports WHERE status = 'pending') AS "open_reports!",
            (SELECT count(*) FROM events WHERE status = 'pending') AS "pending_events!",
            (SELECT count(*) FROM feedbacks WHERE status = 'open') AS "open_feedback!",
            (SELECT count(*) FROM users) AS "accounts!",
            (SELECT count(*) FROM communities) AS "communities!",
            (SELECT count(*) FROM events WHERE status = 'approved' AND end_time > now()) AS "upcoming_events!""#
    )
    .fetch_one(&app.read)
    .await?;
    Ok(Json(overview))
}
