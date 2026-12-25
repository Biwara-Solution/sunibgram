//! What this server tells about itself: `/health`, and a line in the log every minute.

use crate::{
    app::{App, jobs::JOBS},
    platform::{error::Error, http::Numbers, jobs},
};
use axum::{
    Json,
    extract::{Request, State},
    http::StatusCode,
    response::{IntoResponse, Response},
};
use futures_util::TryFutureExt;
use serde_json::json;
use std::time::{Duration, Instant};
use tokio::time::timeout;

/// 503 when this server cannot work, so the load balancer sends people elsewhere. Without Redis the app
/// is slower but works, so that is only reported, like jobs and emails that are late.
pub async fn health(State(app): State<App>, _: Request) -> Response {
    static STARTED: std::sync::LazyLock<Instant> = std::sync::LazyLock::new(Instant::now);
    let second = Duration::from_secs(2);
    let up = |up: bool, otherwise: &'static str| if up { "up" } else { otherwise };
    let works =
        async |pool| timeout(second, sqlx::query!("SELECT 1 AS one").fetch_one(pool).map_err(Error::from)).await;
    let database = matches!(works(&app.write).await, Ok(Ok(_))) && matches!(works(&app.read).await, Ok(Ok(_)));
    let late = jobs::late(&app.read, JOBS, STARTED.elapsed(), chrono::Utc::now()).await;
    if let Ok(late) = &late
        && !late.is_empty()
    {
        tracing::warn!("late jobs: {late:?}");
    }
    let state = json!({
        "database": up(database, "down"),
        "cache": up(app.cache.ping().await.is_ok(), "down"),
        "jobs": up(late.is_ok_and(|late| late.is_empty()), "late"),
        // A few wait now and then. This many means that the mailbox does not take them.
        "email": up(app.mail.waiting().await.is_some_and(|waiting| waiting <= 50), "late"),
    });
    (if database { StatusCode::OK } else { StatusCode::SERVICE_UNAVAILABLE }, Json(state)).into_response()
}

pub async fn log_numbers(app: App, numbers: Numbers) {
    let mut minutes = tokio::time::interval(Duration::from_secs(60));
    loop {
        minutes.tick().await;
        if let Some(line) = numbers.line() {
            let (hits, misses) = app.cache.take_stats();
            let pool = |pool: &sqlx::PgPool| {
                format!("{} of {}", pool.size() as usize - pool.num_idle(), pool.options().get_max_connections())
            };
            tracing::info!(
                "{line}; cache found {hits} of {}; connections in use: read {}, write {}",
                hits + misses,
                pool(&app.read),
                pool(&app.write)
            );
        }
    }
}
