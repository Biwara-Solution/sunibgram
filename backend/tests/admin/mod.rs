mod access;
mod clear_cache;
mod close_user;
mod delete_old_actions;
mod faculties;
mod naming;
mod overview;
mod roles;

use crate::support::{Site, ids};
use axum::http::Method;
use serde_json::{Value, json};
use sqlx::PgPool;
use std::time::Duration;

/// The id of the entry of a list with this name.
fn named(list: &Value, key: &str, name: &str) -> Value {
    let entry = list.as_array().unwrap().iter().find(|entry| entry[key] == name);
    entry.unwrap_or_else(|| panic!("no {name} in {list}")).clone()
}
