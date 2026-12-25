use super::following::found_by;
use crate::{
    app::App,
    features::activity::{self, kind::Kind},
    platform::{
        error::{Result, invalid},
        http::{Json as Body, Me},
    },
};
use axum::{Json, extract::State};
use serde::Deserialize;
use serde_json::{Value, json};

/// Everybody has a row, see `add_account` in `auth`.
pub(super) async fn read(State(app): State<App>, me: Me) -> Result<Json<Value>> {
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
pub(super) struct Private {
    is_private: bool,
}

pub(super) async fn set_private(State(app): State<App>, me: Me, Body(wish): Body<Private>) -> Result<Json<Value>> {
    let mut change = app.write.begin().await?;
    // Locked in the order of `following::hold`.
    sqlx::query!(
        "SELECT user_id FROM users WHERE user_id = $1
            OR NOT $2 AND user_id IN (SELECT requester_id FROM follow_requests WHERE target_id = $1)
        ORDER BY user_id FOR NO KEY UPDATE",
        me.id,
        wish.is_private
    )
    .fetch_all(&mut *change)
    .await?;
    sqlx::query!("UPDATE users SET is_private = $2 WHERE user_id = $1", me.id, wish.is_private)
        .execute(&mut *change)
        .await?;
    let mut accepted = Vec::new();
    if !wish.is_private {
        // A public account has nobody to accept, so everyone who waited follows it now.
        accepted = sqlx::query_scalar!(
            "WITH waited AS (DELETE FROM follow_requests WHERE target_id = $1 RETURNING requester_id)
            INSERT INTO follows (follower_id, following_id) SELECT requester_id, $1 FROM waited
            ON CONFLICT DO NOTHING RETURNING follower_id",
            me.id
        )
        .fetch_all(&mut *change)
        .await?;
        sqlx::query!(
            "UPDATE users SET following_count = following_count + (user_id <> $1)::int,
                follower_count = follower_count + CASE WHEN user_id = $1 THEN cardinality($2::bigint[]) ELSE 0 END
            WHERE user_id = $1 OR user_id = ANY($2)",
            me.id,
            &accepted
        )
        .execute(&mut *change)
        .await?;
    }
    change.commit().await?;
    if !accepted.is_empty() {
        let lists: Vec<String> = accepted.iter().chain([&me.id]).map(|person| found_by(*person)).collect();
        app.cache.forget_tags(&lists).await;
        for requester in accepted {
            activity::tell(&app, Kind::FollowAccepted, me.id, requester, [requester]);
        }
    }
    Ok(Json(json!({ "message": "user settings updated successfully" })))
}

#[derive(Deserialize)]
pub(super) struct Theme {
    user_theme: String,
}

pub(super) async fn set_theme(State(app): State<App>, me: Me, Body(wish): Body<Theme>) -> Result<Json<Value>> {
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
pub(super) struct LikeNotices {
    on: bool,
}

pub(super) async fn set_like_notices(
    State(app): State<App>,
    me: Me,
    Body(wish): Body<LikeNotices>,
) -> Result<Json<Value>> {
    sqlx::query!("UPDATE user_settings SET like_notices = $2 WHERE user_id = $1", me.id, wish.on)
        .execute(&app.write)
        .await?;
    Ok(Json(json!({ "message": "user settings updated successfully" })))
}
