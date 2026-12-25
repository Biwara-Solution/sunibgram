use super::{
    person::{Found, NOT_ADMIN, answers, kept},
    search_people::matching,
    words::words,
};
use crate::{
    app::App,
    features::people::privacy::wants,
    platform::{
        error::Result,
        http::{Me, Query},
    },
};
use axum::{Json, extract::State};
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::AssertSqlSafe;
use std::sync::LazyLock;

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
    kept(app, viewer, &key, async || {
        let mut found: Vec<Found> = Vec::new();
        for source in SOURCES.iter() {
            let more: Vec<Found> =
                sqlx::query_as(AssertSqlSafe(source.as_str())).bind(viewer).bind(most).fetch_all(&app.read).await?;
            add(&mut found, more, most as usize);
            if found.len() >= most as usize {
                break;
            }
        }
        Ok(found)
    })
    .await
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
pub(super) struct Asked {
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

pub(super) async fn suggested(State(app): State<App>, me: Me, Query(asked): Query<Asked>) -> Result<Json<Value>> {
    let found = suggestions(&app, me.id, asked.limit(20)).await?;
    Ok(Json(json!({ "data": answers(&app, found).await? })))
}

pub(super) async fn preview(State(app): State<App>, me: Me) -> Result<Json<Value>> {
    let found = suggestions(&app, me.id, 3).await?;
    Ok(Json(json!({ "data": answers(&app, found).await? })))
}

/// The first Follow buttons of a new student: suggestions, or a search. Never more than 10.
pub(super) async fn onboarding(State(app): State<App>, me: Me, Query(asked): Query<Asked>) -> Result<Json<Value>> {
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
    fn a_limit_stays_within_bounds() {
        let asked = |limit: &str| Asked { q: String::new(), limit: Some(limit.into()) };
        assert_eq!(asked("5").limit(20), 5);
        assert_eq!(asked("0").limit(20), 20);
        assert_eq!(asked("500").limit(10), 10);
        assert_eq!(asked("x").limit(20), 10);
    }
}
