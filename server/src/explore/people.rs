//! Finding people: search, suggestions, who to mention and who to share a post with.

use std::{sync::LazyLock, time::Duration};

use axum::{Json, Router, extract::State, routing::get};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use sqlx::AssertSqlSafe;

use super::{query_required, unblocked};
use crate::{
    app::App,
    core::{
        db::{escape_like, like},
        error::Result,
        http::{Me, Query},
    },
    people::{self, FOUND, blocks::PageCursor, follows::found_by, wants},
};

/// Longer than the app keeps them (5 minutes), so its next question finds them. A follow, block or mute
/// drops them at once.
const KEPT: Duration = Duration::from_secs(10 * 60);
const NOT_ADMIN: &str = "u.role_id NOT IN (SELECT role_id FROM roles WHERE name = 'admin')";

pub fn routes() -> Router<App> {
    Router::new()
        .route("/explore/people", get(search))
        .route("/users/suggested", get(suggested))
        .route("/users/suggested/preview", get(preview))
        .route("/users/onboarding/suggestions", get(onboarding))
        .route("/threads/mention", get(mention))
        .route("/users/search-share", get(to_share_with))
}

/// Someone who was found, as the cache keeps them. Name, photo and faculty have their own copy.
#[derive(Serialize, Deserialize, sqlx::FromRow)]
struct Found {
    id: i64,
    bio: String,
    is_following: bool,
    follows_you: bool,
    mutual_count: i64,
}

#[derive(Serialize)]
struct Person {
    #[serde(rename = "userId")]
    user_id: i64,
    user_profile_pic: String,
    username: String,
    name: String,
    bio: String,
    is_following: bool,
    follows_you: bool,
    faculty: String,
    mutual_count: i64,
}

async fn answers(app: &App, found: Vec<Found>) -> Result<Vec<Person>> {
    let ids: Vec<i64> = found.iter().map(|found| found.id).collect();
    let people = people::load(app, &ids).await?;
    Ok(found
        .into_iter()
        .filter_map(|found| {
            // Someone who is leaving has no name.
            let person = people.get(&found.id).filter(|person| !person.username.is_empty())?;
            Some(Person {
                user_id: found.id,
                user_profile_pic: app.files.url(&person.avatar),
                username: person.username.clone(),
                name: person.name.clone(),
                bio: found.bio,
                is_following: found.is_following,
                follows_you: found.follows_you,
                faculty: person.faculty_name.clone().unwrap_or_default(),
                mutual_count: found.mutual_count,
            })
        })
        .collect())
}

/// Keeps a list of one viewer.
async fn keep(app: &App, viewer: i64, key: &str, found: &[Found]) {
    app.cache.fill(key, &found, KEPT).await;
    app.cache.tag(key, &[FOUND.to_owned(), found_by(viewer)]).await;
}

// Search ----------------------------------------------------------------------------------------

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

/// The words without a leading @, or an error when there are none.
fn words(text: &str) -> Result<&str> {
    match text.trim().trim_start_matches('@') {
        "" => Err(query_required()),
        words => Ok(words),
    }
}

async fn matching(app: &App, viewer: i64, words: &str, limit: i64, offset: i64) -> Result<Vec<Found>> {
    let hash = hex::encode(Sha256::digest(words.to_lowercase()));
    let key = format!("explore:people:{hash}:viewer:{viewer}:from:{offset}:limit:{limit}");
    if let Some(found) = app.cache.get(&key).await {
        return Ok(found);
    }
    let exact = escape_like(words);
    let found: Vec<Found> = sqlx::query_as(AssertSqlSafe(SEARCH.as_str()))
        .bind(viewer)
        .bind(&exact)
        .bind(format!("{exact}%"))
        .bind(like(words))
        .bind(limit)
        .bind(offset)
        .persistent(false)
        .fetch_all(&app.read)
        .await?;
    keep(app, viewer, &key, &found).await;
    Ok(found)
}

#[derive(Deserialize)]
struct Words {
    #[serde(default)]
    q: String,
}

async fn search(
    State(app): State<App>,
    me: Me,
    Query(asked): Query<Words>,
    Query(at): Query<PageCursor>,
) -> Result<Json<Value>> {
    let found = matching(&app, me.id, words(&asked.q)?, at.limit(), at.offset()).await?;
    let meta = at.next(found.len());
    Ok(Json(json!({ "data": answers(&app, found).await?, "meta": meta })))
}

// Suggestions -----------------------------------------------------------------------------------

/// The newest accounts someone follows say enough about who else they may know.
const SUGGEST_FROM: i64 = 500;

/// Where suggestions come from, best first: people followed by those the viewer follows, then the same
/// faculty, then anyone. `$1` is the viewer and `$2` how many.
static SOURCES: LazyLock<[String; 3]> = LazyLock::new(|| {
    let fits = format!(
        "u.user_id <> $1 AND {NOT_ADMIN} AND {}
        AND NOT EXISTS (SELECT 1 FROM follows f WHERE f.follower_id = $1 AND f.following_id = u.user_id)",
        wants("$1", "u.user_id")
    );
    let person = "u.user_id AS id,
        COALESCE((SELECT p.bio FROM user_profiles p WHERE p.user_id = u.user_id), '') AS bio,
        false AS is_following, false AS follows_you";
    // Anyone: people from a random number on, so nothing has to sort everyone.
    let from = |side: &str| {
        format!(
            "(SELECT {person}, 0::bigint AS mutual_count FROM users u, start
            WHERE u.user_id {side} start.id AND {fits} ORDER BY u.user_id LIMIT $2)"
        )
    };
    [
        format!(
            "WITH known AS (
                SELECT theirs.following_id AS id, count(*) AS mutual
                FROM (SELECT following_id FROM follows WHERE follower_id = $1
                    ORDER BY created_at DESC LIMIT {SUGGEST_FROM}) mine
                JOIN follows theirs ON theirs.follower_id = mine.following_id
                GROUP BY theirs.following_id
            )
            SELECT {person}, known.mutual AS mutual_count FROM known JOIN users u ON u.user_id = known.id
            WHERE {fits} ORDER BY known.mutual DESC, u.created_at DESC, u.user_id LIMIT $2"
        ),
        format!(
            "SELECT {person}, 0::bigint AS mutual_count FROM users u
            WHERE u.faculty_id = (SELECT faculty_id FROM users WHERE user_id = $1) AND {fits}
            ORDER BY u.created_at DESC, u.user_id DESC LIMIT $2"
        ),
        format!(
            "WITH start AS (SELECT (random() * max(user_id))::bigint AS id FROM users)
            {} UNION ALL {} LIMIT $2",
            from(">="),
            from("<")
        ),
    ]
});

/// People to follow. Later sources fill what earlier ones leave open, so a new student gets a full list too.
async fn suggestions(app: &App, viewer: i64, most: i64) -> Result<Vec<Found>> {
    let key = format!("explore:suggested:viewer:{viewer}:limit:{most}");
    if let Some(found) = app.cache.get(&key).await {
        return Ok(found);
    }
    let mut found: Vec<Found> = Vec::new();
    for source in SOURCES.iter() {
        let more: Vec<Found> =
            sqlx::query_as(AssertSqlSafe(source.as_str())).bind(viewer).bind(most).fetch_all(&app.read).await?;
        add(&mut found, more, most as usize);
        if found.len() >= most as usize {
            break;
        }
    }
    keep(app, viewer, &key, &found).await;
    Ok(found)
}

/// Adds those who are not there yet, up to `most`.
fn add(found: &mut Vec<Found>, more: Vec<Found>, most: usize) {
    for person in more {
        if found.len() < most && !found.iter().any(|there| there.id == person.id) {
            found.push(person);
        }
    }
}

#[derive(Deserialize)]
struct Asked {
    #[serde(default)]
    q: String,
    limit: Option<String>,
}

impl Asked {
    /// `most` when no limit or one that makes no sense was asked.
    fn limit(&self, most: i64) -> i64 {
        let limit = self.limit.as_deref().and_then(|limit| limit.parse().ok()).unwrap_or(10);
        if (1..=most).contains(&limit) { limit } else { most }
    }
}

async fn suggested(State(app): State<App>, me: Me, Query(asked): Query<Asked>) -> Result<Json<Value>> {
    let found = suggestions(&app, me.id, asked.limit(20)).await?;
    Ok(Json(json!({ "data": answers(&app, found).await? })))
}

async fn preview(State(app): State<App>, me: Me) -> Result<Json<Value>> {
    let found = suggestions(&app, me.id, 3).await?;
    Ok(Json(json!({ "data": answers(&app, found).await? })))
}

/// The first Follow buttons of a new student: suggestions, or a search. Never more than 10.
async fn onboarding(State(app): State<App>, me: Me, Query(asked): Query<Asked>) -> Result<Json<Value>> {
    let most = asked.limit(10);
    let found = if asked.q.trim().is_empty() {
        suggestions(&app, me.id, most).await?
    } else {
        // One more, so that leaving out the viewer still fills the list.
        let mut found = matching(&app, me.id, words(&asked.q)?, most + 1, 0).await?;
        found.retain(|person| person.id != me.id);
        found.truncate(most as usize);
        found
    };
    Ok(Json(json!({ "data": answers(&app, found).await? })))
}

// Mention and share -----------------------------------------------------------------------------

#[derive(sqlx::FromRow)]
struct Named {
    id: i64,
    username: String,
    name: String,
    avatar: String,
}

/// The newest 10 people who match `filter`. The viewer `$1` neither blocked nor muted them, `$2` is what
/// was typed.
fn newest(filter: &str) -> String {
    format!(
        "SELECT u.user_id AS id, u.user_name AS username, u.name,
            COALESCE((SELECT p.avatar_object_name FROM user_profiles p WHERE p.user_id = u.user_id), '') AS avatar
        FROM users u
        WHERE {NOT_ADMIN} AND {} AND {filter}
        ORDER BY u.created_at DESC, u.user_id DESC LIMIT 10",
        wants("$1", "u.user_id")
    )
}

async fn named(app: &App, sql: &'static str, viewer: i64, typed: String) -> Result<Vec<Named>> {
    Ok(sqlx::query_as(AssertSqlSafe(sql)).bind(viewer).bind(typed).persistent(false).fetch_all(&app.read).await?)
}

/// A whole address, such as someone pasted.
fn is_email(text: &str) -> bool {
    text.split_once('@').is_some_and(|(name, domain)| {
        !name.is_empty() && !domain.contains('@') && domain.contains('.') && !domain.ends_with('.')
    })
}

/// People to mention. A whole email finds only its owner, so it never meets a username with the same text.
async fn mention(State(app): State<App>, me: Me, Query(asked): Query<Words>) -> Result<Json<Value>> {
    static BY_EMAIL: LazyLock<String> = LazyLock::new(|| newest("u.email = lower($2)"));
    static BY_NAME: LazyLock<String> = LazyLock::new(|| newest("u.user_name ILIKE $2"));
    let typed = asked.q.trim();
    let typed = typed.strip_prefix('@').unwrap_or(typed);
    let found = match typed {
        "" => Vec::new(),
        email if is_email(email) => named(&app, &BY_EMAIL, me.id, email.to_owned()).await?,
        name => named(&app, &BY_NAME, me.id, like(name)).await?,
    };
    let data: Vec<Value> = found
        .into_iter()
        .map(|person| {
            json!({
                "user_id": person.id.to_string(),
                "username": person.username,
                "name": person.name,
                "user_profile": app.files.url(&person.avatar),
                "is_following": false,
            })
        })
        .collect();
    Ok(Json(json!({ "data": data })))
}

async fn to_share_with(State(app): State<App>, me: Me, Query(asked): Query<Words>) -> Result<Json<Value>> {
    static SHARE: LazyLock<String> =
        LazyLock::new(|| newest("u.user_id <> $1 AND (u.user_name ILIKE $2 OR u.name ILIKE $2)"));
    let typed = asked.q.trim();
    let found = if typed.is_empty() { Vec::new() } else { named(&app, &SHARE, me.id, like(typed)).await? };
    let data: Vec<Value> = found
        .into_iter()
        .map(|person| {
            json!({
                "user_id": person.id,
                "name": person.name,
                "username": person.username,
                "avatar_url": Some(app.files.url(&person.avatar)).filter(|url| !url.is_empty()),
            })
        })
        .collect();
    Ok(Json(json!({ "data": data })))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found(id: i64) -> Found {
        Found { id, bio: String::new(), is_following: false, follows_you: false, mutual_count: 0 }
    }

    #[test]
    fn suggestions_hold_everyone_once() {
        let mut list = vec![found(1)];
        add(&mut list, vec![found(1), found(2), found(3), found(4)], 3);
        assert_eq!(list.iter().map(|person| person.id).collect::<Vec<_>>(), [1, 2, 3]);
    }

    #[test]
    fn a_whole_email_is_told_from_a_name() {
        assert!(is_email("sari.a@binus.ac.id"));
        for name in ["sari", "@binus.ac.id", "sari@", "sari@binus", "sari@binus.", "a@b@c.id"] {
            assert!(!is_email(name), "{name}");
        }
    }

    #[test]
    fn a_limit_stays_within_bounds() {
        let asked = |limit: &str| Asked { q: String::new(), limit: Some(limit.into()) };
        assert_eq!(asked("5").limit(20), 5);
        assert_eq!(asked("0").limit(20), 20);
        assert_eq!(asked("500").limit(10), 10);
        assert_eq!(asked("x").limit(20), 10);
    }
}
