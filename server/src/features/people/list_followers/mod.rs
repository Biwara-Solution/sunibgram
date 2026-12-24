use super::{
    paging::NextPage,
    person::{FollowView, views_with_follow},
    privacy::{is_private, tie},
};
use crate::{
    app::App,
    platform::{
        db::start_of,
        error::Result,
        http::{Cursor, Me, Path, Query},
    },
};
use axum::{Json, extract::State};
use serde::Serialize;

#[derive(Serialize)]
pub(super) struct People {
    data: Vec<FollowView>,
    meta: NextPage,
}

pub(super) async fn following(
    State(app): State<App>,
    me: Me,
    Path(user): Path<i64>,
    Query(at): Query<Cursor>,
) -> Result<Json<People>> {
    people_around(&app, me.id, user, at, false).await
}

pub(super) async fn followers(
    State(app): State<App>,
    me: Me,
    Path(user): Path<i64>,
    Query(at): Query<Cursor>,
) -> Result<Json<People>> {
    people_around(&app, me.id, user, at, true).await
}

/// The people around a private account are as private as its posts.
async fn people_around(app: &App, viewer: i64, user: i64, at: Cursor, followers: bool) -> Result<Json<People>> {
    let tie = tie(app, viewer, user).await?;
    if viewer != user && tie.private && !tie.following {
        return Err(is_private());
    }
    let (before, id) = start_of(&at)?;
    let found = sqlx::query!(
        r#"SELECT u.user_id, f.created_at AS "created_at!" FROM (
            SELECT follower_id AS person, created_at FROM follows WHERE following_id = $2 AND $3
            UNION ALL SELECT following_id, created_at FROM follows WHERE follower_id = $2 AND NOT $3
        ) f JOIN users u ON u.user_id = f.person
        WHERE f.created_at <= $4 AND (f.created_at, u.user_id) < ($4, $5) AND u.delete_after IS NULL
            AND NOT EXISTS (SELECT 1 FROM user_blocks b WHERE b.blocker_id = $1 AND b.blocked_id = u.user_id)
            AND NOT EXISTS (SELECT 1 FROM user_blocks b WHERE b.blocker_id = u.user_id AND b.blocked_id = $1)
        ORDER BY f.created_at DESC, u.user_id DESC LIMIT $6"#,
        viewer,
        user,
        followers,
        before,
        id,
        at.limit() as i64
    )
    .fetch_all(&app.read)
    .await?;
    let meta = NextPage::after(&found, at.limit(), |row| (row.created_at, row.user_id));
    let ids: Vec<i64> = found.into_iter().map(|row| row.user_id).collect();
    Ok(Json(People { data: views_with_follow(app, viewer, &ids).await?, meta }))
}
