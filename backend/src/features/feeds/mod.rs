mod add_feed;
mod delete_feed;
mod feed;
mod list_feeds;
mod order_feeds;
mod save_feed;
mod show_feed;

use crate::app::App;
use axum::{
    Router,
    routing::{get, post, put},
};

pub fn routes() -> Router<App> {
    Router::new()
        .route("/feeds", get(list_feeds::mine).post(save_feed::create))
        .route("/feeds/order", put(order_feeds::set_order))
        .route("/feeds/{id}", get(show_feed::one).put(save_feed::change).delete(delete_feed::delete))
        .route("/feeds/{id}/threads", get(show_feed::posts))
        .route("/feeds/{id}/add", post(add_feed::add).delete(add_feed::remove))
}
