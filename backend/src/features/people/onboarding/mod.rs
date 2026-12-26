use super::person::user_not_found;
use crate::{
    app::App,
    platform::{
        error::{Result, invalid},
        http::Me,
    },
};
use axum::{Json, extract::State};
use serde_json::{Value, json};

/// How many people a new student is asked to follow. Fewer when the app has fewer.
const FOLLOW_FIRST: i64 = 5;

struct Onboarding {
    done: bool,
    required: i64,
    /// Also counts private accounts that still have to answer, so nobody gets stuck on them.
    following: i64,
}

async fn onboarding(app: &App, me: i64) -> Result<Onboarding> {
    let row = sqlx::query!(
        r#"SELECT onboarding_completed, following_count
                + (SELECT count(*) FROM follow_requests WHERE requester_id = $1) AS "following!",
            (SELECT count(*) FROM (SELECT 1 FROM users u JOIN roles r ON r.role_id = u.role_id
                WHERE r.name <> 'admin' AND u.user_id <> $1 AND u.delete_after IS NULL LIMIT $2) others) AS "required!"
        FROM users WHERE user_id = $1"#,
        me,
        FOLLOW_FIRST
    )
    .fetch_optional(&app.write)
    .await?
    .ok_or_else(user_not_found)?;
    Ok(Onboarding { done: row.onboarding_completed, required: row.required, following: row.following })
}

pub(super) async fn onboarding_status(State(app): State<App>, me: Me) -> Result<Json<Value>> {
    let now = onboarding(&app, me.id).await?;
    Ok(Json(json!({ "required_follows": now.required, "following_count": now.following })))
}

pub(super) async fn complete_onboarding(State(app): State<App>, me: Me) -> Result<Json<Value>> {
    let now = onboarding(&app, me.id).await?;
    if !now.done {
        if now.following < now.required {
            return Err(invalid("follow_more", format!("must follow at least {} people to continue", now.required))
                .with("required", now.required));
        }
        sqlx::query!("UPDATE users SET onboarding_completed = true WHERE user_id = $1", me.id)
            .execute(&app.write)
            .await?;
    }
    Ok(Json(json!({ "message": "onboarding completed successfully" })))
}
