mod add_members;
mod create_group;
mod crypto;
mod delete_group;
pub mod demo;
mod edit_message;
mod leave_group;
mod list_chats;
mod list_members;
mod list_messages;
mod live;
pub mod message;
mod mute;
mod open_private;
mod react;
mod read_messages;
mod remove_member;
mod room;
mod seat;
mod send_message;
mod share_post;
mod unsend_message;
mod update_group;
mod view;

use crate::{app::App, platform::http::once};
use axum::{
    Router,
    middleware::from_fn_with_state,
    routing::{delete, get, patch, post},
};

pub fn routes(app: &App) -> Router<App> {
    Router::new()
        .route(
            "/chats/rooms/{id}/messages",
            get(list_messages::page).merge(post(send_message::send).layer(from_fn_with_state(app.clone(), once))),
        )
        .route("/chats/messages/{id}", patch(edit_message::edit).delete(unsend_message::unsend))
        .route("/chats/messages/read", post(read_messages::mark_read))
        .route("/chats/messages/{id}/reactions", post(react::react))
        .route("/chats/messages/{id}/reactions/{emoji}", delete(react::unreact))
        .route("/chats/rooms/private", post(open_private::create_private))
        .route("/chats/rooms/group", post(create_group::create_group).layer(from_fn_with_state(app.clone(), once)))
        .route("/chats/rooms", get(list_chats::list))
        .route("/chats/unread", get(list_chats::unread))
        .route(
            "/chats/rooms/{id}",
            get(list_chats::one).patch(update_group::update_group).delete(delete_group::delete_group),
        )
        .route("/chats/rooms/{id}/members", get(list_members::group_members).post(add_members::add_members))
        .route("/chats/rooms/{id}/members/{user_id}", delete(remove_member::remove_member))
        .route("/chats/rooms/{id}/leave", delete(leave_group::leave))
        .route("/chats/rooms/{id}/mute", post(mute::mute))
        .route("/threads/{id}/share/chat", post(share_post::share).layer(from_fn_with_state(app.clone(), once)))
}

/// Outside of /api: the token comes in another header here.
pub fn live_routes() -> Router<App> {
    Router::new().route("/ws", get(live::connect))
}
