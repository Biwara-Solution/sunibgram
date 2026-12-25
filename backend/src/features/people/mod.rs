mod block;
mod blocked_and_muted;
mod edit_profile;
mod follow;
mod follow_requests;
pub mod following;
mod list_followers;
mod mute;
mod onboarding;
pub mod paging;
pub mod person;
pub mod privacy;
pub mod rules;
mod settings;
pub mod show_profile;
mod username_history;

pub use self::person::{FOUND, Person, forget, load, user_not_found, views, views_with_follow};
pub use self::privacy::{blocked_among, is_blocked, may_see, tie};

use crate::app::App;
use axum::{
    Router,
    routing::{delete, get, post, put},
};

pub fn routes() -> Router<App> {
    Router::new()
        .route("/users/me/blocks", get(blocked_and_muted::blocked))
        .route("/users/{id}/block", post(block::block))
        .route("/users/{id}/unblock", delete(block::unblock))
        .route("/users/me/mutes", get(blocked_and_muted::muted))
        .route("/users/{id}/mute", post(mute::mute))
        .route("/users/{id}/unmute", delete(mute::unmute))
        .route("/users/{id}/follow", post(follow::follow))
        .route("/users/{id}/unfollow", delete(follow::unfollow))
        .route("/follows/me/requests/{id}", post(follow_requests::accept).delete(follow_requests::decline))
        .route("/follows/me/requested", get(follow_requests::requested))
        .route("/follows/{id}/following", get(list_followers::following))
        .route("/follows/{id}/followers", get(list_followers::followers))
        .route("/profile/me", get(show_profile::mine).put(edit_profile::update))
        .route("/profile/me/onboarding/status", get(onboarding::onboarding_status))
        .route("/profile/me/onboarding/complete", post(onboarding::complete_onboarding))
        .route("/profile/{id}", get(show_profile::of_user))
        .route("/profile/{id}/username-history", get(username_history::username_history))
        .route("/user-settings/me", get(settings::read).put(settings::set_private))
        .route("/user-settings/me/theme", put(settings::set_theme))
        .route("/user-settings/me/like-notices", put(settings::set_like_notices))
}
