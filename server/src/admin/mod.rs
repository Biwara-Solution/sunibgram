//! What only admins do: the overview, people, the lists they keep, the copies in Redis and the database
//! page. The short lists that students read are in [`lists`].

use axum::{
    Json, Router,
    extract::State,
    middleware::from_fn_with_state,
    routing::{get, post},
};
use serde::Serialize;
use serde_json::{Value, json};

use crate::{
    app::App,
    core::{
        error::Result,
        http::{Page, admins_only},
    },
};

pub mod lists;
pub mod schema;
pub mod users;

pub fn routes(app: &App) -> Router<App> {
    let admin = Router::new()
        .route("/admin/overview", get(overview))
        .route("/admin/cache/clear", post(clear_cache))
        .merge(users::routes())
        .merge(schema::routes())
        .merge(lists::admin_routes())
        .route_layer(from_fn_with_state(app.clone(), admins_only));
    admin.merge(lists::routes())
}

/// What a visitor reads before signing in.
pub fn open_routes() -> Router<App> {
    lists::open_routes()
}

/// One page of a list that admins work through.
#[derive(Serialize)]
pub struct Paged<T> {
    data: Vec<T>,
    meta: Meta,
}

#[derive(Serialize)]
struct Meta {
    total: i64,
    page: i64,
    limit: i64,
}

impl<T> Paged<T> {
    pub fn new(data: Vec<T>, total: i64, page: &Page) -> Self {
        Self { data, meta: Meta { total, page: page.page, limit: page.limit } }
    }
}

#[derive(Serialize)]
struct Overview {
    open_reports: i64,
    pending_events: i64,
    open_feedback: i64,
    accounts: i64,
    communities: i64,
    upcoming_events: i64,
}

async fn overview(State(app): State<App>) -> Result<Json<Overview>> {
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

/// Sign-ins, limits and waiting emails exist only in Redis, so they stay.
const KEPT: &[&str] = &["session:", "refresh:", "ratelimit:", "email:"];

async fn clear_cache(State(app): State<App>) -> Result<Json<Value>> {
    app.cache.clear_except(KEPT).await?;
    Ok(Json(json!({ "message": "cache cleared successfully" })))
}
