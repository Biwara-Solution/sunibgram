use super::list_users::{Account, Row};
use crate::{
    app::App,
    features::people::person::user_not_found,
    platform::{error::Result, http::Path},
};
use axum::{Json, extract::State};
use serde::Serialize;

#[derive(Serialize)]
pub(super) struct Details {
    #[serde(flatten)]
    account: Account,
    follower_count: i32,
    post_count: i64,
    report_count: i64,
}

pub(super) async fn one(State(app): State<App>, Path(user): Path<i64>) -> Result<Json<Details>> {
    let found = sqlx::query!(
        r#"SELECT u.user_id, u.name, u.user_name, u.email, r.name AS role_name,
            COALESCE(p.avatar_object_name, '') AS "avatar!", u.faculty_id, f.faculty_name AS "faculty_name?",
            u.created_at, u.closed_at, u.closed_reason, u.follower_count,
            (SELECT count(*) FROM threads t WHERE t.user_id = u.user_id AND t.type <> 'REPOST') AS "posts!",
            (SELECT count(*) FROM reports s WHERE s.reported_user_id = u.user_id) AS "reports!"
        FROM users u
        JOIN roles r ON r.role_id = u.role_id
        LEFT JOIN user_profiles p ON p.user_id = u.user_id
        LEFT JOIN faculties f ON f.faculty_id = u.faculty_id
        WHERE u.user_id = $1 AND (u.delete_after IS NULL OR u.closed_at IS NOT NULL)"#,
        user
    )
    .fetch_optional(&app.read)
    .await?
    .ok_or_else(user_not_found)?;
    let row = Row {
        user_id: found.user_id,
        name: found.name,
        user_name: found.user_name,
        email: found.email,
        role_name: found.role_name,
        avatar: found.avatar,
        faculty_id: found.faculty_id,
        faculty_name: found.faculty_name,
        created_at: found.created_at,
        closed_at: found.closed_at,
        closed_reason: found.closed_reason,
    };
    Ok(Json(Details {
        account: row.view(&app),
        follower_count: found.follower_count,
        post_count: found.posts,
        report_count: found.reports,
    }))
}
