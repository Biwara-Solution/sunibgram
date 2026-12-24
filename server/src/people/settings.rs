//! Settings of an account.

use axum::{
    Json, Router,
    extract::State,
    routing::{get, put},
};
use serde::Deserialize;
use serde_json::{Value, json};

use super::follows::accept_request;
use crate::{
    app::App,
    core::{
        error::{Result, invalid},
        http::{Json as Body, Me},
    },
};

pub fn routes() -> Router<App> {
    Router::new()
        .route("/user-settings/me", get(read).put(set_private))
        .route("/user-settings/me/theme", put(set_theme))
        .route("/user-settings/me/like-notices", put(set_like_notices))
}

/// Everybody has a row, see `add_account` in `auth`.
async fn read(State(app): State<App>, me: Me) -> Result<Json<Value>> {
    let mine = sqlx::query!(
        "SELECT u.is_private, s.user_theme, s.like_notices, s.archive_after_days
        FROM users u JOIN user_settings s ON s.user_id = u.user_id WHERE u.user_id = $1",
        me.id
    )
    .fetch_one(&app.read)
    .await?;
    Ok(Json(json!({
        "user_id": me.id,
        "is_private": mine.is_private,
        "user_theme": mine.user_theme,
        "like_notices": mine.like_notices,
        "archive_after_days": mine.archive_after_days,
    })))
}

#[derive(Deserialize)]
struct Private {
    is_private: bool,
}

async fn set_private(State(app): State<App>, me: Me, Body(wish): Body<Private>) -> Result<Json<Value>> {
    sqlx::query!("UPDATE users SET is_private = $2 WHERE user_id = $1", me.id, wish.is_private)
        .execute(&app.write)
        .await?;
    if !wish.is_private {
        // A public account has nobody to accept, so everyone who waited follows it now.
        let waiting = sqlx::query_scalar!("SELECT requester_id FROM follow_requests WHERE target_id = $1", me.id)
            .fetch_all(&app.write)
            .await?;
        for requester in waiting {
            match accept_request(&app, me.id, requester).await {
                Err(error) if !error.is("request_not_found") && !error.is("already_following") => return Err(error),
                _ => {}
            }
        }
    }
    Ok(Json(json!({ "message": "user settings updated successfully" })))
}

#[derive(Deserialize)]
struct Theme {
    user_theme: String,
}

async fn set_theme(State(app): State<App>, me: Me, Body(wish): Body<Theme>) -> Result<Json<Value>> {
    let theme = wish.user_theme.trim().to_lowercase();
    if !matches!(theme.as_str(), "black" | "white" | "system") {
        return Err(invalid("bad_request", "invalid user theme"));
    }
    sqlx::query!("UPDATE user_settings SET user_theme = $2 WHERE user_id = $1", me.id, theme)
        .execute(&app.write)
        .await?;
    Ok(Json(json!({ "message": "user theme updated successfully" })))
}

#[derive(Deserialize)]
struct LikeNotices {
    on: bool,
}

async fn set_like_notices(State(app): State<App>, me: Me, Body(wish): Body<LikeNotices>) -> Result<Json<Value>> {
    sqlx::query!("UPDATE user_settings SET like_notices = $2 WHERE user_id = $1", me.id, wish.on)
        .execute(&app.write)
        .await?;
    Ok(Json(json!({ "message": "user settings updated successfully" })))
}
