//! The demo data, and the start on a database.

mod demo;
mod migrate;
mod schema;

use crate::{posts::number, support::Site};
use sqlx::{AssertSqlSafe, ConnectOptions, PgPool};
use sunibgram::{
    app::seed,
    platform::{config::Database, db},
};

/// Each row is a counter that differs from the rows it counts.
pub const DRIFT: &str = include_str!("../../loadtest/counts.sql");

/// The settings of the database of this test.
fn settings(db: &PgPool) -> Database {
    let options = db.connect_options();
    Database {
        host: options.get_host().to_owned(),
        port: options.get_port(),
        user: options.get_username().to_owned(),
        password: decoded(options.to_url_lossy().password().unwrap_or_default()),
        name: options.get_database().expect("a test has its own database").to_owned(),
        ssl_mode: Default::default(),
        max_connections: 5,
    }
}

/// A password as it was before it went into an address.
fn decoded(encoded: &str) -> String {
    let mut parts = encoded.split('%');
    let mut bytes = parts.next().unwrap_or_default().as_bytes().to_vec();
    for part in parts {
        bytes.extend(hex::decode(&part[..2]).expect("two digits after %"));
        bytes.extend(&part.as_bytes()[2..]);
    }
    String::from_utf8(bytes).expect("a password is text")
}
