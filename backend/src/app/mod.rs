//! What every request can use, and the order in which a request passes the layers.

mod health;
mod jobs;
mod routes;
pub mod seed;
pub mod serve;
mod site;

use std::{ops::Deref, sync::Arc};

use sqlx::PgPool;
use tokio_util::{sync::CancellationToken, task::TaskTracker};

use crate::platform::{cache::Cache, config::Config, files::Files, live::Live, mail::Mail};

#[derive(Clone)]
pub struct App(Arc<Parts>);

pub struct Parts {
    pub config: Config,
    /// Changes, and reads that decide about a change.
    pub write: PgPool,
    pub read: PgPool,
    pub cache: Cache,
    pub files: Files,
    pub mail: Mail,
    pub live: Live,
    /// Work that goes on after the answer, such as notices. The server waits for it when it stops.
    pub tasks: TaskTracker,
    pub stopping: CancellationToken,
}

impl Deref for App {
    type Target = Parts;

    fn deref(&self) -> &Parts {
        &self.0
    }
}

impl App {
    pub fn new(parts: Parts) -> Self {
        Self(Arc::new(parts))
    }
}
