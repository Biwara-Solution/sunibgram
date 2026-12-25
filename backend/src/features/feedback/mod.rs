mod answer_feedback;
mod list_feedback;
mod report_crash;
mod rules;
mod send_feedback;

use crate::{
    app::App,
    platform::http::{admins_only, once},
};
use axum::{
    Router,
    middleware::from_fn_with_state,
    routing::{get, patch, post},
};

pub fn routes(app: &App) -> Router<App> {
    let admin = Router::new()
        .route("/feedback", get(list_feedback::all))
        .route("/feedback/{id}/status", patch(answer_feedback::set_status))
        .route_layer(from_fn_with_state(app.clone(), admins_only));
    admin
        .route("/feedback", post(send_feedback::send).layer(from_fn_with_state(app.clone(), once)))
        .route("/feedback/crash", post(report_crash::crash))
}
