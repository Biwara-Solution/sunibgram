mod answer_request;
mod ban;
mod delete_community;
mod join;
mod keep_on_top;
mod list_members;
mod list_posts;
mod set_role;
mod update_community;

use crate::support::{Answer, Person, Site, ids, photo, post_id};
use axum::http::Method;
use futures_util::future::join_all;
use serde_json::{Value, json};
use sqlx::PgPool;

/// Every member is counted once.
async fn count_is_right(site: &Site, community: i64) -> i64 {
    let rows = site.number(&format!("SELECT count(*) FROM community_members WHERE community_id = {community}")).await;
    let counted =
        site.number(&format!("SELECT member_count::bigint FROM communities WHERE community_id = {community}")).await;
    assert_eq!(counted, rows, "the count of members");
    rows
}

async fn category(site: &Site) -> String {
    let id: uuid::Uuid = sqlx::query_scalar("SELECT id FROM categories LIMIT 1").fetch_one(site.db()).await.unwrap();
    id.to_string()
}

async fn set_role(site: &Site, community: i64, who: &Person, whom: &Person, role: &str) -> Answer {
    site.patch(&format!("/api/communities/{community}/members/{}/role", whom.id), who, json!({ "role": role })).await
}

async fn ban(site: &Site, community: i64, who: &Person, whom: i64, reason: &str) -> Answer {
    site.put(&format!("/api/communities/{community}/bans/{whom}"), who, json!({ "reason": reason })).await
}

async fn write_in(site: &Site, community: i64, who: &Person, content: &str) -> i64 {
    let path = format!("/api/communities/{community}/threads");
    post_id(&site.form(Method::POST, &path, Some(who), &[("content", content)], &[]).await.ok())
}

/// Sends the whole form of an edit.
async fn edit(
    site: &Site,
    community: i64,
    who: &Person,
    name: &str,
    more: &[(&str, &str)],
    files: &[(&str, &str, &[u8])],
) -> Answer {
    let category = category(site).await;
    let mut fields = vec![("name", name), ("category_id", category.as_str())];
    fields.extend_from_slice(more);
    site.form(Method::PUT, &format!("/api/communities/{community}"), Some(who), &fields, files).await
}
