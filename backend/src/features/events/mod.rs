mod cancel_event;
mod create_event;
mod event;
mod form;
mod join;
mod list_events;
mod list_posts;
mod pin_post;
mod review_event;
mod show_event;
mod update_event;

use crate::{
    app::App,
    platform::http::{admins_only, once},
};
use axum::{
    Router,
    middleware::from_fn_with_state,
    routing::{delete, get, patch, post},
};

pub fn routes(app: &App) -> Router<App> {
    let admin = Router::new()
        .route("/events/admin", get(review_event::for_admin))
        .route("/events/{id}/approve", patch(review_event::approve))
        .route("/events/{id}/decline", patch(review_event::decline))
        .route("/events/{id}/revision", patch(review_event::ask_revision))
        .route_layer(from_fn_with_state(app.clone(), admins_only));
    Router::new()
        .route(
            "/events",
            get(list_events::all).merge(post(create_event::create).layer(from_fn_with_state(app.clone(), once))),
        )
        .route("/events/{id}", get(show_event::one).put(update_event::update).delete(cancel_event::remove))
        .route("/events/{id}/threads", get(list_posts::posts))
        .route("/events/{id}/threads/{thread_id}/pin", post(pin_post::pin))
        .route("/events/{id}/threads/{thread_id}/unpin", delete(pin_post::unpin))
        .route("/events/{id}/join", post(join::join))
        .route("/events/{id}/leave", delete(join::leave))
        .merge(admin)
}
