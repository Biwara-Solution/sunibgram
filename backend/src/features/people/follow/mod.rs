use super::{
    following::{connect, disconnect, found_by, hold, take_request},
    privacy::{is_blocked, tie_in},
};
use crate::{
    app::App,
    features::activity::{self, kind::Kind},
    platform::{
        error::{Result, invalid},
        http::{Me, Path},
    },
};
use axum::{Json, extract::State};
use serde_json::{Value, json};

pub(super) async fn follow(State(app): State<App>, me: Me, Path(other): Path<i64>) -> Result<Json<Value>> {
    if me.id == other {
        return Err(invalid("follow_self", "cannot follow yourself"));
    }
    let mut change = app.write.begin().await?;
    // First, so a block or a change to private at the same moment is seen here, or waits for this.
    hold(&mut change, me.id, other).await?;
    let tie = tie_in(&mut *change, me.id, other).await?;
    if tie.blocked {
        return Err(is_blocked());
    }
    if tie.following {
        return Err(invalid("already_following", "already following"));
    }
    if tie.private {
        let asked = sqlx::query!(
            "INSERT INTO follow_requests (target_id, requester_id) VALUES ($1, $2) ON CONFLICT DO NOTHING",
            other,
            me.id
        )
        .execute(&mut *change)
        .await?;
        if asked.rows_affected() > 0 {
            let notice = activity::save_follow_request(&mut change, me.id, other).await?;
            change.commit().await?;
            notice.announce(&app).await;
        }
        return Ok(Json(json!({ "message": "requested successfully", "requested": true })));
    }
    take_request(&mut change, me.id, other).await?;
    connect(&mut change, me.id, other).await?;
    change.commit().await?;
    app.cache.forget_tags(&[found_by(me.id), found_by(other)]).await;
    activity::tell(&app, Kind::Follow, me.id, other, [other]);
    Ok(Json(json!({ "message": "followed successfully", "requested": false })))
}

pub(super) async fn unfollow(State(app): State<App>, me: Me, Path(other): Path<i64>) -> Result<Json<Value>> {
    if !disconnect(&app, me.id, other).await? {
        return Err(invalid("not_following", "not following"));
    }
    Ok(Json(json!({ "message": "unfollowed successfully" })))
}
