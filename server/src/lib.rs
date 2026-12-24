//! The server of Sunibgram. One folder for each feature, with its routes, rules and SQL together.

use std::time::Duration;

use axum::{Router, middleware::from_fn_with_state};

use crate::{
    app::App,
    core::{files, http::signed_in, jobs::Job},
};

pub mod activity;
pub mod admin;
pub mod app;
pub mod auth;
pub mod communities;
pub mod community_events;
pub mod core;
pub mod events;
pub mod explore;
pub mod messages;
pub mod collections;
pub mod core;
pub mod feedback;
pub mod feeds;
pub mod insights;
pub mod people;
pub mod posts;
pub mod reports;
pub mod seed;
pub mod serve;

/// Everything under /api.
pub fn routes(app: &App) -> Router<App> {
    let inside = Router::new()
        .merge(activity::routes())
        .merge(admin::routes(app))
        .merge(auth::routes())
        .merge(communities::routes(app))
        .merge(community_events::routes())
        .merge(events::routes(app))
        .merge(explore::routes())
        .merge(messages::routes(app))
        .merge(collections::routes())
        .merge(feedback::routes(app))
        .merge(feeds::routes())
        .merge(insights::routes())
        .merge(people::routes())
        .merge(posts::routes(app))
        .merge(reports::routes(app))
        .layer(from_fn_with_state(app.clone(), signed_in));
    inside.merge(auth::open_routes(app)).merge(admin::open_routes())
}

const MINUTE: Duration = Duration::from_secs(60);
const HOUR: Duration = Duration::from_secs(60 * 60);

pub const JOBS: &[Job] = &[
    Job { name: "feed scores", every: MINUTE, run: |app| Box::pin(posts::seen::score_posts(app)) },
    Job { name: "count views", every: MINUTE, run: |app| Box::pin(posts::seen::count_views(app)) },
    Job {
        name: "archive old posts",
        every: HOUR,
        run: |app| Box::pin(async move { posts::archive::archive_old(&app, None).await }),
    },
    Job { name: "delete old seen posts", every: HOUR, run: |app| Box::pin(posts::seen::delete_old(app)) },
    Job {
        name: "event reminders",
        every: Duration::from_secs(10 * 60),
        run: |app| Box::pin(activity::remind_of_events(app)),
    },
    Job { name: "delete accounts", every: HOUR, run: |app| Box::pin(auth::leaving::delete_due(app)) },
    Job { name: "delete files", every: MINUTE, run: |app| Box::pin(files::delete_waiting(app)) },
    Job { name: "delete old codes", every: HOUR, run: |app| Box::pin(auth::codes::delete_old(app)) },
    Job { name: "delete old sessions", every: HOUR, run: |app| Box::pin(auth::delete_old_sessions(app)) },
    Job { name: "send emails again", every: HOUR, run: |app| Box::pin(async move { app.mail.retry_later().await }) },
    Job {
        name: "delete old notices",
        every: Duration::from_secs(24 * 60 * 60),
        run: |app| Box::pin(activity::delete_old(app)),
    },
];
