mod add_comment;
mod comment;
mod create_event;
mod delete_comment;
mod delete_event;
mod edit_comment;
mod event;
mod form;
mod list_comments;
mod list_events;
mod pin_comment;
mod react;
mod show_event;
mod update_event;

use crate::app::App;
use axum::{
    Router,
    routing::{get, post, put},
};

pub fn routes() -> Router<App> {
    Router::new()
        .route("/community-events/{id}/comments", get(list_comments::list).post(add_comment::add))
        .route("/community-events/{id}/comments/{comment}", put(edit_comment::edit).delete(delete_comment::delete))
        .route("/community-events/{id}/comments/{comment}/pin", post(pin_comment::pin).delete(pin_comment::unpin))
        .route("/communities/{id}/community-events", post(create_event::create).get(list_events::list))
        .route("/community-events/{id}", get(show_event::one).put(update_event::update).delete(delete_event::delete))
        .route("/community-events/{id}/reaction", put(react::react))
}
