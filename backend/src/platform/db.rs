//! Postgres: one pool for changes and one for reading, so slow lists never hold up a new post.

use std::{
    sync::Mutex,
    time::{Duration, Instant},
};

use chrono::{DateTime, Utc};
use sqlx::{
    Arguments, ConnectOptions, Connection, PgPool, Postgres, QueryBuilder,
    migrate::Migrator,
    postgres::{PgArguments, PgConnectOptions, PgPoolOptions},
};
use tokio::time::timeout;
use tracing::log::LevelFilter;

use super::{
    config::Database,
    error::{Error, invalid},
    http::Cursor,
};

pub static MIGRATIONS: Migrator = sqlx::migrate!();

fn options(config: &Database) -> PgConnectOptions {
    PgConnectOptions::new()
        .host(&config.host)
        .port(config.port)
        .username(&config.user)
        .password(&config.password)
        .database(&config.name)
        .ssl_mode(config.ssl_mode)
        // The log has the query without its values: they can hold private messages and emails.
        .log_statements(LevelFilter::Off)
        .log_slow_statements(LevelFilter::Warn, Duration::from_millis(300))
}

/// Settings of every connection that answers requests.
pub fn limits(options: PgConnectOptions) -> PgConnectOptions {
    options.options([
        // A page that takes longer than this is already lost.
        ("statement_timeout", "10000"),
        ("idle_in_transaction_session_timeout", "30000"),
        // Compiling the privacy rules of a list took seconds, running them takes milliseconds.
        ("jit", "off"),
        // Starting helpers for one small query costs more than they save when many people ask at once.
        ("max_parallel_workers_per_gather", "0"),
    ])
}

/// The pool for changes and the pool for reading. All servers together must stay below the number of
/// connections that Postgres allows, 100 by default.
pub fn pools(config: &Database) -> (PgPool, PgPool) {
    // Two jobs can run at once. Each holds one connection and works on another.
    let write = (config.max_connections / 3).max(4);
    let read = (config.max_connections - config.max_connections / 3).max(2);
    (pool(options(config), write), pool(options(config), read))
}

/// The last moment at which a connection turned out to be dead.
static BROKEN: Mutex<Option<Instant>> = Mutex::new(None);

pub fn connection_broke() {
    *BROKEN.lock().expect("never poisoned") = Some(Instant::now());
}

pub fn pool(options: PgConnectOptions, size: u32) -> PgPool {
    PgPoolOptions::new()
        .max_connections(size)
        .acquire_timeout(Duration::from_secs(3))
        .max_lifetime(Duration::from_secs(30 * 60))
        .idle_timeout(Duration::from_secs(5 * 60))
        // Asking before every query whether the connection still works costs as much as a query. So it is only
        // asked after a while without work, and when another one broke since this one was opened. Without that,
        // each connection from before a restart of Postgres makes one request fail.
        .test_before_acquire(false)
        .before_acquire(|connection, meta| {
            Box::pin(async move {
                let broken = *BROKEN.lock().expect("never poisoned");
                let doubtful =
                    meta.idle_for > Duration::from_secs(10) || broken.is_some_and(|at| at.elapsed() < meta.age);
                Ok(!doubtful || matches!(timeout(Duration::from_millis(500), connection.ping()).await, Ok(Ok(()))))
            })
        })
        .connect_lazy_with(limits(options))
}

/// Brings the database to the newest shape. Servers that start together wait for each other.
pub async fn migrate(config: &Database) -> Result<(), String> {
    // Making all tables is slow, and the log would get every line of them.
    let options = options(config).log_slow_statements(LevelFilter::Off, Duration::ZERO);
    let mut connection = options.connect().await.map_err(|error| format!("no database: {error}"))?;
    let old: bool = sqlx::query_scalar(
        "SELECT to_regclass('public.threads') IS NOT NULL AND to_regclass('public._sqlx_migrations') IS NULL",
    )
    .fetch_one(&mut connection)
    .await
    .map_err(|error| error.to_string())?;
    if old {
        return Err(
            "this database is from before the rewrite, and this version cannot read it: use an empty one".into()
        );
    }
    // An older version must start on a database that a newer one changed. Otherwise nobody can go back after a
    // bad release. `docs/database.md` says what a change may do so that this works.
    let mut migrations = Migrator { migrations: MIGRATIONS.migrations.clone(), ..Migrator::DEFAULT };
    migrations.set_ignore_missing(true);
    migrations.run(&mut connection).await.map_err(|error| format!("database not changed: {error}"))
}

/// Starts a query whose SQL is put together. `$1` is the viewer, as in every rule about who may see what.
pub fn for_viewer(viewer: i64, start: impl Into<String>) -> QueryBuilder<Postgres> {
    let mut first = PgArguments::default();
    first.add(viewer).expect("a number");
    QueryBuilder::with_arguments(start, first)
}

/// Names the last row of a page in a list that is newest first.
pub fn cursor(at: DateTime<Utc>, id: i64) -> String {
    format!("{}_{id}", at.timestamp_micros())
}

/// Where a page starts: before everything for the first one.
pub fn start_of(at: &Cursor) -> Result<(DateTime<Utc>, i64), Error> {
    if at.is_first() { Ok((DateTime::<Utc>::MAX_UTC, i64::MAX)) } else { read_cursor(at.at()) }
}

pub fn read_cursor(cursor: &str) -> Result<(DateTime<Utc>, i64), Error> {
    let read = || {
        let (at, id) = cursor.split_once('_')?;
        Some((DateTime::from_timestamp_micros(at.parse().ok()?)?, id.parse().ok()?))
    };
    read().ok_or_else(invalid_cursor)
}

pub fn invalid_cursor() -> Error {
    invalid("bad_request", "invalid cursor")
}

/// Text for LIKE that finds `words` anywhere, with the wildcards in it taken literally.
pub fn like(words: &str) -> String {
    format!("%{}%", escape_like(words))
}

pub fn escape_like(words: &str) -> String {
    words.replace('\\', "\\\\").replace('%', "\\%").replace('_', "\\_")
}

#[cfg(test)]
mod tests {
    #[test]
    fn wildcards_in_a_search_are_letters() {
        assert_eq!(super::like(r"50%_\"), r"%50\%\_\\%");
    }
}
