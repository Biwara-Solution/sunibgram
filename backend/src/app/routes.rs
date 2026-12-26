//! Every address of the API.

use axum::{Router, middleware::from_fn_with_state};

use crate::{
    app::App,
    features::{
        activity, admin, auth, collections, communities, community_events, events, explore, feedback, feeds, gifs,
        insights, messages, people, posts, reports,
    },
    platform::http::signed_in,
};

/// Everything under /api.
pub fn routes(app: &App) -> Router<App> {
    let inside = Router::new()
        .merge(activity::routes())
        .merge(admin::routes(app))
        .merge(auth::routes())
        .merge(communities::routes(app))
        .merge(community_events::routes(app))
        .merge(events::routes(app))
        .merge(explore::routes())
        .merge(messages::routes(app))
        .merge(collections::routes())
        .merge(feedback::routes(app))
        .merge(feeds::routes())
        .merge(gifs::routes())
        .merge(insights::routes())
        .merge(people::routes())
        .merge(posts::routes(app))
        .merge(reports::routes(app))
        .layer(from_fn_with_state(app.clone(), signed_in));
    inside.merge(auth::open_routes(app)).merge(admin::open_routes())
}
