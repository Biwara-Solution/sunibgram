use super::{post::forget, visible::find_visible};
use crate::{
    app::App,
    platform::{
        error::{Result, forbidden, invalid, not_found},
        http::{Json as Body, Me, Path, done},
    },
};
use axum::{Json, extract::State};
use chrono::Utc;
use serde::Deserialize;
use serde_json::Value;

#[derive(Deserialize)]
pub(super) struct Vote {
    #[serde(default)]
    option_id: i64,
}

pub(super) async fn vote(
    State(app): State<App>,
    me: Me,
    Path(id): Path<i64>,
    Body(vote): Body<Vote>,
) -> Result<Json<Value>> {
    if vote.option_id == 0 {
        return Err(invalid("bad_request", "option_id is required"));
    }
    let post = find_visible(&app, me.id, id).await?;
    if post.user_id == me.id {
        return Err(forbidden("own_poll", "forbidden: cannot vote on your own poll"));
    }
    let mut change = app.write.begin().await?;
    // One vote at a time per poll. Otherwise two quick changes both take the old choice away.
    let poll = sqlx::query!("SELECT poll_id, ends_at FROM thread_polls WHERE thread_id = $1 FOR UPDATE", post.id)
        .fetch_optional(&mut *change)
        .await?
        .ok_or_else(|| not_found("poll_not_found", "poll not found"))?;
    if poll.ends_at <= Utc::now() {
        return Err(invalid("poll_ended", "poll has ended"));
    }
    let of = sqlx::query_scalar!("SELECT poll_id FROM thread_poll_options WHERE option_id = $1", vote.option_id)
        .fetch_optional(&mut *change)
        .await?
        .ok_or_else(|| not_found("option_not_found", "option not found"))?;
    if of != poll.poll_id {
        return Err(invalid("bad_request", "option does not belong to poll"));
    }
    let before = sqlx::query_scalar!(
        "SELECT option_id FROM thread_poll_votes WHERE poll_id = $1 AND user_id = $2",
        poll.poll_id,
        me.id
    )
    .fetch_optional(&mut *change)
    .await?;
    if before != Some(vote.option_id) {
        sqlx::query!(
            "INSERT INTO thread_poll_votes (poll_id, user_id, option_id) VALUES ($1, $2, $3)
            ON CONFLICT (poll_id, user_id) DO UPDATE SET option_id = excluded.option_id",
            poll.poll_id,
            me.id,
            vote.option_id
        )
        .execute(&mut *change)
        .await?;
        sqlx::query!(
            "UPDATE thread_poll_options SET vote_count = GREATEST(vote_count + CASE WHEN option_id = $2 THEN 1 ELSE -1 END, 0)
            WHERE poll_id = $1 AND (option_id = $2 OR option_id = $3)",
            poll.poll_id,
            vote.option_id,
            before
        )
        .execute(&mut *change)
        .await?;
        if before.is_none() {
            sqlx::query!("UPDATE thread_polls SET total_votes = total_votes + 1 WHERE poll_id = $1", poll.poll_id)
                .execute(&mut *change)
                .await?;
        }
        change.commit().await?;
        forget(&app, &[post.id]).await;
    }
    done("vote cast successfully")
}
