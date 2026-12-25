use super::{person::NOT_ADMIN, words::Words};
use crate::{
    app::App,
    features::people::privacy::wants,
    platform::{
        db::like,
        error::Result,
        http::{Me, Query},
    },
};
use axum::{Json, extract::State};
use serde_json::{Value, json};
use sqlx::AssertSqlSafe;
use std::sync::LazyLock;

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
pub(super) async fn mention(State(app): State<App>, me: Me, Query(asked): Query<Words>) -> Result<Json<Value>> {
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

pub(super) async fn to_share_with(State(app): State<App>, me: Me, Query(asked): Query<Words>) -> Result<Json<Value>> {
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

    #[test]
    fn a_whole_email_is_told_from_a_name() {
        assert!(is_email("sari.a@binus.ac.id"));
        for name in ["sari", "@binus.ac.id", "sari@", "sari@binus", "sari@binus.", "a@b@c.id"] {
            assert!(!is_email(name), "{name}");
        }
    }
}
