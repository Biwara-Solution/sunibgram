mod of_post;
mod period;
mod summary;

use crate::app::App;
use axum::{Router, routing::get};

pub fn routes() -> Router<App> {
    Router::new().route("/insights", get(summary::summary)).route("/insights/posts/{id}", get(of_post::one))
}
