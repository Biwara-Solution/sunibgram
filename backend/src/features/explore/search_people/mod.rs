use super::{
    person::{Found, NOT_ADMIN, answers, kept},
    words::{Words, unblocked, words},
};
use crate::{
    app::App,
    features::people::paging::PageCursor,
    platform::{
        db::{escape_like, like},
        error::Result,
        http::{Me, Query},
    },
};
use axum::{Json, extract::State};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use sqlx::AssertSqlSafe;
use std::sync::LazyLock;

/// First gathers matches: people the viewer follows, names that start with the words, names and bios that
/// contain them. Then ranks them: the exact name, followed people, names that start with the words, and the
/// rest by followers.
// shortcut: each source gives 300 matches. Raise it when people page past that for a common word.
static SEARCH: LazyLock<String> = LazyLock::new(|| {
    format!(
        "WITH found AS (
            (SELECT u.user_id FROM follows f JOIN users u ON u.user_id = f.following_id
                WHERE f.follower_id = $1 AND (u.user_name ILIKE $4 OR u.name ILIKE $4) LIMIT 300)
            UNION (SELECT user_id FROM users WHERE user_name ILIKE $3 OR name ILIKE $3
                ORDER BY length(user_name), user_id LIMIT 300)
            UNION (SELECT user_id FROM users WHERE user_name ILIKE $4 OR name ILIKE $4
                ORDER BY created_at DESC LIMIT 300)
            UNION (SELECT user_id FROM user_profiles WHERE bio ILIKE $4 ORDER BY user_id DESC LIMIT 300)
        ), page AS (
            SELECT u.user_id AS id, u.user_name ILIKE $2 AS is_exact,
                (u.user_name ILIKE $3 OR u.name ILIKE $3) AS is_start,
                EXISTS (SELECT 1 FROM follows f WHERE f.follower_id = $1 AND f.following_id = u.user_id)
                    AS is_following,
                u.follower_count
            FROM users u
            WHERE u.user_id IN (SELECT user_id FROM found) AND u.delete_after IS NULL AND {NOT_ADMIN} AND {}
            ORDER BY is_exact DESC, is_following DESC, is_start DESC, follower_count DESC, id
            LIMIT $5 OFFSET $6
        )
        SELECT page.id, COALESCE(p.bio, '') AS bio, page.is_following,
            EXISTS (SELECT 1 FROM follows f WHERE f.follower_id = page.id AND f.following_id = $1) AS follows_you,
            (SELECT count(*) FROM follows mine
                JOIN follows theirs ON theirs.follower_id = mine.following_id AND theirs.following_id = page.id
                WHERE mine.follower_id = $1) AS mutual_count
        FROM page LEFT JOIN user_profiles p ON p.user_id = page.id
        ORDER BY is_exact DESC, is_following DESC, is_start DESC, follower_count DESC, page.id",
        unblocked("u.user_id")
    )
});

pub(super) async fn matching(app: &App, viewer: i64, words: &str, limit: i64, offset: i64) -> Result<Vec<Found>> {
    let hash = hex::encode(Sha256::digest(words.to_lowercase()));
    let key = format!("explore:people:{hash}:viewer:{viewer}:from:{offset}:limit:{limit}");
    kept(app, viewer, &key, async || {
        let exact = escape_like(words);
        Ok(sqlx::query_as(AssertSqlSafe(SEARCH.as_str()))
            .bind(viewer)
            .bind(&exact)
            .bind(format!("{exact}%"))
            .bind(like(words))
            .bind(limit)
            .bind(offset)
            .persistent(false)
            .fetch_all(&app.read)
            .await?)
    })
    .await
}

pub(super) async fn search(
    State(app): State<App>,
    me: Me,
    Query(asked): Query<Words>,
    Query(at): Query<PageCursor>,
) -> Result<Json<Value>> {
    let found = matching(&app, me.id, words(&asked.q)?, at.limit(), at.offset()).await?;
    let meta = at.next(found.len());
    Ok(Json(json!({ "data": answers(&app, found).await?, "meta": meta })))
}
