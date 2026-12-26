//! Tests that need Postgres and Redis. Each one gets a database of its own, a Redis number of its own and a
//! storage in memory, so they run at the same time. They are one program, because that builds faster.
//!
//! `DATABASE_URL` names a server that may make databases. `TEST_REDIS_ADDR` is 127.0.0.1:6399 when empty.

mod access;
mod activity;
mod admin;
mod auth;
mod collections;
mod communities;
mod community_events;
mod database;
mod events;
mod explore;
mod feed;
mod feedback;
mod feeds;
mod gifs;
mod insights;
mod messages;
mod people;
mod platform;
mod posts;
mod reports;
mod structure;
mod support;
