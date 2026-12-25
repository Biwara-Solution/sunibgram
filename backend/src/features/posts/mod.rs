pub mod archive_old;
mod archive_post;
mod content;
mod copy_link;
mod count_new;
pub mod count_views;
pub mod create_post;
pub mod delete_old_seen;
pub mod delete_post;
mod edit_post;
mod faculty_posts;
pub mod filter;
mod for_you;
mod hide;
mod like;
pub mod list;
mod list_archive;
mod mark_seen;
mod mark_visit;
mod my_lists;
mod pin;
mod poll;
pub mod post;
mod posts_of_person;
mod quotes;
mod reactions;
mod replies;
mod reply_permission;
mod repost;
mod save;
pub mod score_posts;
mod show_post;
pub mod view;
pub mod visible;
mod vote;

pub use self::post::{find, forget, load, newest_in_community, newest_of_event};

use crate::{app::App, platform::http::once};
use axum::{
    Router,
    middleware::from_fn_with_state,
    routing::{delete, get, patch, post, put},
};

pub fn routes(app: &App) -> Router<App> {
    Router::new()
        .route("/threads/archive", get(list_archive::read))
        .route("/threads/archive/old", get(archive_old::count_old))
        .route("/threads/archive/after", put(archive_old::archive_after))
        .route("/threads/{id}/archive", post(archive_post::archive).delete(archive_post::restore))
        .route("/threads/following", get(my_lists::following))
        .route("/threads/faculty", get(faculty_posts::faculty))
        .route("/threads/user/{id}", get(posts_of_person::by_user))
        .route("/threads/user/{id}/media", get(posts_of_person::media_by_user))
        .route("/threads/user/{id}/replies", get(posts_of_person::replies_by_user))
        .route("/threads/user/{id}/reposts", get(posts_of_person::reposts_by_user))
        .route("/threads/{id}", get(show_post::one))
        .route("/threads/{id}/chain", get(replies::chain))
        .route("/threads/{id}/quotes", get(quotes::quotes))
        .route("/likes", get(my_lists::liked))
        .route("/bookmarks", get(my_lists::saved))
        .route("/threads/{id}/like", post(like::like))
        .route("/threads/{id}/unlike", delete(like::unlike))
        .route("/threads/{id}/bookmark", post(save::save))
        .route("/threads/{id}/unbookmark", delete(save::unsave))
        .route("/threads/{id}/repost", post(repost::repost))
        .route("/threads/{id}/unrepost", delete(repost::unrepost))
        .route("/threads/{id}/poll/vote", post(vote::vote))
        .route("/threads/{id}/share/copy", post(copy_link::copy_link))
        .route("/threads/{id}/pin", post(pin::pin))
        .route("/threads/{id}/unpin", delete(pin::unpin))
        .route("/threads/{id}/reactions", get(reactions::reactions))
        .route("/threads/seen", post(mark_seen::mark_seen))
        .route("/threads/{id}/visit", post(mark_visit::mark_visit))
        .route("/threads/{id}/hide", post(hide::hide).delete(hide::unhide))
        .route(
            "/threads",
            get(for_you::read).merge(post(create_post::new_post).layer(from_fn_with_state(app.clone(), once))),
        )
        .route("/threads/{id}", put(edit_post::edit).delete(delete_post::delete))
        .route("/threads/{id}/reply-permission", patch(reply_permission::set_reply_permission))
        .route("/threads/feed/new-count", get(count_new::count_new))
}
