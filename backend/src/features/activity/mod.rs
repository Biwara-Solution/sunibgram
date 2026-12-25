pub mod delete_old_notices;
pub mod kind;
mod list_notices;
mod read_notices;
pub mod remind_of_events;
mod remove_notice;
pub mod tell;
mod tell_answer;

pub use self::{
    tell::{tell, tell_mentioned},
    tell_answer::{save_about_event, save_follow_request, save_post_removed},
};

use crate::app::App;
use axum::{
    Router,
    routing::{delete, get, post},
};

pub fn routes() -> Router<App> {
    Router::new()
        .route("/notifications", get(list_notices::list))
        .route("/notifications/new-count", get(read_notices::count_new))
        .route("/notifications/read", post(read_notices::mark_read))
        .route("/notifications/{id}", delete(remove_notice::remove))
}
