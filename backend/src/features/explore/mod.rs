mod name_people;
mod person;
mod search_communities;
mod search_people;
mod search_posts;
mod suggest_people;
mod topics;
pub mod words;

use crate::app::App;
use axum::{Router, routing::get};

pub fn routes() -> Router<App> {
    Router::new()
        .route("/explore/top", get(search_posts::top))
        .route("/explore/latest", get(search_posts::latest))
        .route("/explore/communities", get(search_communities::communities))
        .route("/explore/people", get(search_people::search))
        .route("/users/suggested", get(suggest_people::suggested))
        .route("/users/suggested/preview", get(suggest_people::preview))
        .route("/users/onboarding/suggestions", get(suggest_people::onboarding))
        .route("/threads/mention", get(name_people::mention))
        .route("/users/search-share", get(name_people::to_share_with))
        .route("/hashtags/topics", get(topics::topics))
}
