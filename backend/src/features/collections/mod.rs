mod add_post;
mod change_collection;
mod collection;
mod create_collection;
mod delete_collection;
mod list_collections;
mod show_collection;

use crate::app::App;
use axum::{
    Router,
    routing::{delete, get},
};

pub fn routes() -> Router<App> {
    Router::new()
        .route("/bookmark-collections", get(list_collections::mine).post(create_collection::create))
        .route(
            "/bookmark-collections/{id}",
            get(show_collection::one).patch(change_collection::change).delete(delete_collection::remove),
        )
        .route("/bookmark-collections/{id}/threads", get(show_collection::posts).post(add_post::add_post))
        .route("/bookmark-collections/{id}/threads/{thread}", delete(add_post::remove_post))
}
