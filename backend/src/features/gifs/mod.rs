pub mod address;
mod search_gifs;

use crate::app::App;
use axum::{Router, routing::get};

pub fn routes() -> Router<App> {
    Router::new().route("/gifs", get(search_gifs::search))
}
