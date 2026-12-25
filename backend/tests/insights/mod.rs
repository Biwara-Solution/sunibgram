mod summary;

use crate::support::{Person, Site, ids};
use serde_json::{Value, json};
use sqlx::PgPool;

/// Today in Jakarta.
const TODAY: &str = "(now() AT TIME ZONE 'Asia/Jakarta')::date";

async fn counting_began(site: &Site, days_ago: i64) {
    site.run(&format!(
        "UPDATE _sqlx_migrations SET installed_on = now() - interval '{days_ago} days' WHERE version = 1"
    ))
    .await;
}

/// Views of a post on the day this many days before today.
async fn viewed(site: &Site, post: i64, author: &Person, days_ago: i64, place: &str, views: i64) {
    site.run(&format!(
        "INSERT INTO post_views (thread_id, day, place, author_id, views)
        VALUES ({post}, {TODAY} - {days_ago}, '{place}', {}, {views})",
        author.id
    ))
    .await;
}
