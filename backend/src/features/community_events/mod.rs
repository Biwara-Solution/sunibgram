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

use crate::{app::App, platform::http::once};
use axum::{
    Router,
    middleware::from_fn_with_state,
    routing::{get, post, put},
};

pub fn routes(app: &App) -> Router<App> {
    let once = || from_fn_with_state(app.clone(), once);
    Router::new()
        .route("/community-events/{id}/comments", get(list_comments::list).merge(post(add_comment::add).layer(once())))
        .route("/community-events/{id}/comments/{comment}", put(edit_comment::edit).delete(delete_comment::delete))
        .route("/community-events/{id}/comments/{comment}/pin", post(pin_comment::pin).delete(pin_comment::unpin))
        .route(
            "/communities/{id}/community-events",
            get(list_events::list).merge(post(create_event::create).layer(once())),
        )
        .route("/community-events/{id}", get(show_event::one).put(update_event::update).delete(delete_event::delete))
        .route("/community-events/{id}/reaction", put(react::react))
}
