use super::post::{Post, find, post_not_found};
use crate::{
    app::App,
    features::people::privacy::stays,
    platform::error::{Error, Result, forbidden},
};
use serde_json::json;
use sqlx::AssertSqlSafe;
use std::sync::LazyLock;

/// SQL that says whether the viewer may see what the person in `{table}.user_id` did: private account,
/// block, mute, account that is about to be deleted.
pub fn author(table: &str) -> String {
    let stays = stays(&format!("{table}.user_id"));
    format!(
        "({table}.user_id = $1 OR (
            (NOT EXISTS (SELECT 1 FROM users p WHERE p.user_id = {table}.user_id AND p.is_private)
                OR EXISTS (SELECT 1 FROM follows f WHERE f.follower_id = $1 AND f.following_id = {table}.user_id))
            AND NOT EXISTS (SELECT 1 FROM user_blocks b WHERE b.blocker_id = $1 AND b.blocked_id = {table}.user_id)
            AND NOT EXISTS (SELECT 1 FROM user_blocks b WHERE b.blocker_id = {table}.user_id AND b.blocked_id = $1)
            AND NOT EXISTS (SELECT 1 FROM user_mutes m WHERE m.user_id = $1 AND m.muted_user_id = {table}.user_id)
            AND {stays}))"
    )
}

/// Adds the archive and the community. An archived post takes its replies along: a conversation leaves and
/// comes back as a whole. A community is hidden from someone it banned, except what they posted there.
fn post(table: &str) -> String {
    let author = author(table);
    format!(
        "({author}
            AND ({table}.archived_at IS NULL OR {table}.archived_at > now())
            AND ({table}.root_id IS NULL OR NOT EXISTS (
                SELECT 1 FROM threads first WHERE first.thread_id = {table}.root_id AND first.archived_at <= now()))
            AND ({table}.community_id IS NULL
                OR (EXISTS (SELECT 1 FROM communities c
                        WHERE c.community_id = {table}.community_id AND c.visibility = 'PUBLIC')
                    AND ({table}.user_id = $1 OR NOT EXISTS (SELECT 1 FROM community_bans ban
                        WHERE ban.community_id = {table}.community_id AND ban.user_id = $1)))
                OR EXISTS (SELECT 1 FROM community_members cm
                    WHERE cm.community_id = {table}.community_id AND cm.user_id = $1)))"
    )
}

/// True for a post in `threads` that the viewer may see. A repost needs the post behind it to be visible.
pub static VISIBLE: LazyLock<String> = LazyLock::new(|| {
    format!(
        "({} AND (threads.type <> 'REPOST' OR EXISTS (
            SELECT 1 FROM threads src WHERE src.thread_id = threads.original_thread_id AND {})))",
        post("threads"),
        post("src")
    )
});

/// Drops a reply when the viewer may not see the post it answers. People still find their own reply when
/// that post was deleted. Others do not: it could have been private.
pub static PARENT_VISIBLE: LazyLock<String> = LazyLock::new(|| {
    format!(
        "(threads.parent_id IS NULL
            OR EXISTS (SELECT 1 FROM threads parent WHERE parent.thread_id = threads.parent_id AND {})
            OR threads.user_id = $1
                AND NOT EXISTS (SELECT 1 FROM threads parent WHERE parent.thread_id = threads.parent_id))",
        post("parent")
    )
});

/// Those of `ids` that the viewer may see.
pub async fn among(app: &App, viewer: i64, ids: &[i64]) -> Result<Vec<i64>> {
    static AMONG: LazyLock<String> = LazyLock::new(|| {
        // The inner SELECT hides how many ids there are. Without it Postgres plans these long rules again for
        // every short list, which takes forty times longer than running them.
        format!(
            "SELECT threads.thread_id FROM threads WHERE threads.thread_id = ANY(ARRAY(SELECT unnest($2))) AND {}",
            *VISIBLE
        )
    });
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    Ok(sqlx::query_scalar(AssertSqlSafe(AMONG.as_str())).bind(viewer).bind(ids).fetch_all(&app.read).await?)
}

pub async fn can_see(app: &App, viewer: i64, id: i64) -> Result<bool> {
    Ok(!among(app, viewer, &[id]).await?.is_empty())
}

/// The post that a viewer acts on, such as to like, save, repost, share or vote. A repost stands for the
/// post behind it. A post that the viewer may not see is not found.
pub async fn find_visible(app: &App, viewer: i64, id: i64) -> Result<Post> {
    let mut post = find(app, id).await?;
    if let Some(original) = post.original_id.filter(|_| post.is_repost()) {
        post = find(app, original).await?;
    }
    if can_see(app, viewer, post.id).await? { Ok(post) } else { Err(post_not_found()) }
}

/// Says why the viewer may not open a post, so the app can tell them what to do. A block is never
/// mentioned: that post is simply not found.
pub async fn why_hidden(app: &App, viewer: i64, id: i64) -> Result<Error> {
    let why = sqlx::query!(
        r#"SELECT t.user_id, u.user_name, c.community_id AS "community_id?", c.name AS "community_name?", CASE
            WHEN t.user_id = $1 THEN 'ended'
            WHEN u.is_private AND NOT EXISTS (
                SELECT 1 FROM follows f WHERE f.follower_id = $1 AND f.following_id = t.user_id) THEN 'private'
            WHEN EXISTS (SELECT 1 FROM community_bans ban
                WHERE ban.community_id = c.community_id AND ban.user_id = $1) THEN 'banned'
            WHEN c.visibility <> 'PUBLIC' AND NOT EXISTS (SELECT 1 FROM community_members m
                WHERE m.community_id = c.community_id AND m.user_id = $1) THEN 'members'
            WHEN t.archived_at <= now() THEN CASE t.archive_rule WHEN 'day' THEN 'ended' END
            WHEN EXISTS (SELECT 1 FROM user_mutes m WHERE m.user_id = $1 AND m.muted_user_id = t.user_id) THEN 'muted'
            END AS reason
        FROM threads opened
        JOIN threads t ON t.thread_id =
            CASE WHEN opened.type = 'REPOST' THEN opened.original_thread_id ELSE opened.thread_id END
        JOIN users u ON u.user_id = t.user_id AND u.delete_after IS NULL
        LEFT JOIN communities c ON c.community_id = t.community_id
        WHERE opened.thread_id = $2
            AND (t.user_id <> $1 OR t.archived_at <= now() AND t.archive_rule = 'day')
            AND NOT EXISTS (SELECT 1 FROM user_blocks b
                WHERE (b.blocker_id, b.blocked_id) IN (($1, t.user_id), (t.user_id, $1)))"#,
        viewer,
        id
    )
    .fetch_optional(&app.read)
    .await?;
    let Some((why, reason)) = why.and_then(|mut why| why.reason.take().map(|reason| (why, reason))) else {
        return Ok(post_not_found());
    };
    // Only what the person can act on. Someone outside a community does not learn who posts there.
    let hidden = match reason.as_str() {
        "members" | "banned" => {
            json!({ "reason": reason, "community_id": why.community_id, "community_name": why.community_name })
        }
        _ => json!({ "reason": reason, "user_id": why.user_id, "username": why.user_name }),
    };
    Ok(forbidden("post_hidden", "you cannot see this post").with("hidden", hidden))
}
