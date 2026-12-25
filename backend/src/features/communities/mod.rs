mod answer_request;
mod ask_to_join;
mod ban;
pub mod community;
mod create_community;
mod delete_community;
mod form;
mod join;
mod keep_on_top;
mod list_members;
mod list_posts;
mod member;
mod new_post;
mod person;
mod pin_post;
mod remove_member;
mod set_role;
mod show_community;
mod take_out_post;
mod update_community;

use crate::{app::App, platform::http::once};
use axum::{
    Router,
    middleware::from_fn_with_state,
    routing::{delete, get, patch, post, put},
};

pub fn routes(app: &App) -> Router<App> {
    Router::new()
        .route("/communities/{id}/join", post(join::join))
        .route("/communities/{id}/leave", delete(join::leave))
        .route("/communities/{id}/members", get(list_members::members))
        .route("/communities/{id}/members/{user}", delete(remove_member::remove))
        .route("/communities/{id}/members/{user}/role", patch(set_role::set_role))
        .route("/communities/{id}/bans", get(ban::bans))
        .route("/communities/{id}/bans/{user}", put(ban::ban).delete(ban::lift_ban))
        .route(
            "/communities/{id}/requests",
            post(ask_to_join::ask).delete(ask_to_join::cancel).get(answer_request::requests),
        )
        .route("/communities/{id}/requests/{user}/approve", post(answer_request::approve))
        .route("/communities/{id}/requests/{user}/decline", post(answer_request::decline))
        .route("/communities", post(create_community::create))
        .route(
            "/communities/{id}",
            get(show_community::one).put(update_community::update).delete(delete_community::delete),
        )
        .route(
            "/communities/{id}/threads",
            get(list_posts::threads).merge(post(new_post::new_post).layer(from_fn_with_state(app.clone(), once))),
        )
        .route("/communities/{id}/threads/media", get(list_posts::media))
        .route("/communities/{id}/threads/{thread}", delete(take_out_post::take_out))
        .route("/communities/{id}/threads/{thread}/pin", post(pin_post::pin_post))
        .route("/communities/{id}/threads/{thread}/unpin", delete(pin_post::unpin_post))
        .route("/communities/{id}/pin", post(keep_on_top::keep_on_top))
        .route("/communities/{id}/unpin", delete(keep_on_top::take_off_top))
}
