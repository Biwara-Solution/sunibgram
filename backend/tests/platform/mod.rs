//! What every part uses: copies in Redis, timed jobs, uploads, limits and the emails that wait.

mod cache;
mod files;
mod http;
mod jobs;
mod mail;
mod site;

use crate::{
    posts::number,
    support::{ORIGIN, Site},
};
use axum::{
    body::Body,
    extract::Request,
    http::{Method, header},
};
use chrono::{DateTime, TimeDelta, Utc};
use futures_util::future::join_all;
use serde_json::{Value, json};
use sqlx::PgPool;
use std::{
    sync::atomic::{AtomicUsize, Ordering},
    time::Duration,
};
use sunibgram::platform::jobs::{Job, late, run_once};
use tokio_util::{sync::CancellationToken, task::TaskTracker};

const MINUTES: Duration = Duration::from_secs(5 * 60);
