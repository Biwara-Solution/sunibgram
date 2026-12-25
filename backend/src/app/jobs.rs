//! What runs again and again. When a job is late, `/health` says so.

use std::time::Duration;

use crate::{
    features::{activity, admin, auth, posts},
    platform::{files, jobs::Job},
};

const MINUTE: Duration = Duration::from_secs(60);
const HOUR: Duration = Duration::from_secs(60 * 60);

pub const JOBS: &[Job] = &[
    Job { name: "feed scores", every: MINUTE, run: |app| Box::pin(posts::score_posts::score_posts(app)) },
    Job { name: "count views", every: MINUTE, run: |app| Box::pin(posts::count_views::count_views(app)) },
    Job {
        name: "archive old posts",
        every: HOUR,
        run: |app| Box::pin(async move { posts::archive_old::archive_old(&app, None).await }),
    },
    Job { name: "delete old seen posts", every: HOUR, run: |app| Box::pin(posts::delete_old_seen::delete_old(app)) },
    Job {
        name: "event reminders",
        every: Duration::from_secs(10 * 60),
        run: |app| Box::pin(activity::remind_of_events::remind_of_events(app)),
    },
    Job { name: "delete accounts", every: HOUR, run: |app| Box::pin(auth::delete_account::delete_due(app)) },
    Job { name: "delete files", every: MINUTE, run: |app| Box::pin(files::delete_waiting(app)) },
    Job { name: "delete old codes", every: HOUR, run: |app| Box::pin(auth::delete_old_codes::delete_old(app)) },
    Job {
        name: "delete old sessions",
        every: HOUR,
        run: |app| Box::pin(auth::delete_old_sessions::delete_old_sessions(app)),
    },
    Job { name: "send emails again", every: HOUR, run: |app| Box::pin(async move { app.mail.retry_later().await }) },
    Job {
        name: "delete old notices",
        every: Duration::from_secs(24 * 60 * 60),
        run: |app| Box::pin(activity::delete_old_notices::delete_old(app)),
    },
    Job {
        name: "delete old admin actions",
        every: Duration::from_secs(24 * 60 * 60),
        run: |app| Box::pin(admin::delete_old_actions::delete_old(app)),
    },
];
