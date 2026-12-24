use super::period::counted_since;
use crate::{
    app::App,
    features::posts::post::post_not_found,
    platform::{
        error::{Result, forbidden},
        http::{Me, Path},
        text,
    },
};
use axum::{Json, extract::State};
use serde::Serialize;

#[derive(Serialize)]
pub(super) struct OfPost {
    views: i64,
    profile_visits: i32,
    follows: i32,
    /// Set when the post is older than counting.
    counted_since: Option<String>,
}

pub(super) async fn one(State(app): State<App>, me: Me, Path(id): Path<i64>) -> Result<Json<OfPost>> {
    let since = counted_since(&app).await?;
    let post = sqlx::query!(
        r#"SELECT user_id, profile_visits, follows_from, created_at,
            COALESCE((SELECT sum(views) FROM post_views v WHERE v.thread_id = t.thread_id), 0) AS "views!"
        FROM threads t WHERE thread_id = $1"#,
        id
    )
    .fetch_optional(&app.read)
    .await?
    .ok_or_else(post_not_found)?;
    if post.user_id != me.id {
        return Err(forbidden("not_your_post", "forbidden"));
    }
    Ok(Json(OfPost {
        views: post.views,
        profile_visits: post.profile_visits,
        follows: post.follows_from,
        counted_since: (post.created_at < since).then(|| text::time(since)),
    }))
}
