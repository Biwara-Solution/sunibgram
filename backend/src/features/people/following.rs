use super::follow_requests::request_not_found;
use crate::{
    app::App,
    platform::error::{Result, invalid},
};
use sqlx::{Postgres, Transaction};

pub(super) async fn connect(app: &App, follower: i64, following: i64, must_have_asked: bool) -> Result<()> {
    let mut change = app.write.begin().await?;
    hold(&mut change, follower, following).await?;
    let asked = take_request(&mut change, follower, following).await?;
    if must_have_asked && !asked {
        return Err(request_not_found());
    }
    let made = sqlx::query!(
        "INSERT INTO follows (follower_id, following_id) VALUES ($1, $2) ON CONFLICT DO NOTHING",
        follower,
        following
    )
    .execute(&mut *change)
    .await?;
    if made.rows_affected() == 0 {
        return Err(invalid("already_following", "already following"));
    }
    count(&mut change, follower, following, 1).await?;
    change.commit().await?;
    app.cache.forget_tags(&[found_by(follower), found_by(following)]).await;
    Ok(())
}

/// Also takes back a request. False when there was nothing to end.
pub async fn disconnect(app: &App, follower: i64, following: i64) -> Result<bool> {
    let mut change = app.write.begin().await?;
    hold(&mut change, follower, following).await?;
    let ended = sqlx::query!("DELETE FROM follows WHERE follower_id = $1 AND following_id = $2", follower, following)
        .execute(&mut *change)
        .await?;
    let asked = take_request(&mut change, follower, following).await?;
    let followed = ended.rows_affected() > 0;
    if followed {
        count(&mut change, follower, following, -1).await?;
    }
    change.commit().await?;
    app.cache.forget_tags(&[found_by(follower), found_by(following)]).await;
    Ok(followed || asked)
}

/// Every cached search page of one person.
pub fn found_by(viewer: i64) -> String {
    format!("explore:viewer:{viewer}")
}

pub(super) async fn take_request(change: &mut Transaction<'_, Postgres>, requester: i64, target: i64) -> Result<bool> {
    let taken =
        sqlx::query!("DELETE FROM follow_requests WHERE target_id = $1 AND requester_id = $2", target, requester)
            .execute(&mut **change)
            .await?;
    Ok(taken.rows_affected() > 0)
}

/// Locks both people before anything else, for the same reason as in `posts::post::hold`. In the order of the
/// ids, so two people who follow each other at the same moment never wait for one another.
async fn hold(change: &mut Transaction<'_, Postgres>, follower: i64, following: i64) -> Result<()> {
    sqlx::query_scalar!(
        "SELECT user_id FROM users WHERE user_id IN ($1, $2) ORDER BY user_id FOR NO KEY UPDATE",
        follower,
        following
    )
    .fetch_all(&mut **change)
    .await?;
    Ok(())
}

async fn count(change: &mut Transaction<'_, Postgres>, follower: i64, following: i64, by: i32) -> Result<()> {
    sqlx::query!(
        "UPDATE users u SET
            following_count = GREATEST(u.following_count + CASE WHEN u.user_id = $1 THEN $3 ELSE 0 END, 0),
            follower_count = GREATEST(u.follower_count + CASE WHEN u.user_id = $2 THEN $3 ELSE 0 END, 0)
        WHERE u.user_id IN ($1, $2)",
        follower,
        following,
        by
    )
    .execute(&mut **change)
    .await?;
    Ok(())
}
