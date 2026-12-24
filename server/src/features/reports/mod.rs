mod answer_report;
mod list_reports;
mod report;
mod send_report;
mod show_report;

use crate::{app::App, platform::http::admins_only};
use axum::{
    Router,
    middleware::from_fn_with_state,
    routing::{delete, get, post, put},
};

pub fn routes(app: &App) -> Router<App> {
    let admin = Router::new()
        .route("/reports", get(list_reports::all))
        .route("/reports/{id}", get(show_report::one))
        .route("/reports/{id}/status", put(answer_report::set_status))
        .route("/reports/{id}/post", delete(answer_report::remove_post))
        .route_layer(from_fn_with_state(app.clone(), admins_only));
    admin.route("/reports", post(send_report::report))
}
