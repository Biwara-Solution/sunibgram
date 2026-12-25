use super::{
    following::{connect, disconnect},
    privacy::{is_blocked, tie},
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
    let tie = tie(&app, me.id, other).await?;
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
        .execute(&app.write)
        .await?;
        if asked.rows_affected() > 0 {
            activity::tell(&app, Kind::FollowRequest, me.id, other, [other]);
        }
        return Ok(Json(json!({ "message": "requested successfully", "requested": true })));
    }
    connect(&app, me.id, other, false).await?;
    activity::tell(&app, Kind::Follow, me.id, other, [other]);
    Ok(Json(json!({ "message": "followed successfully", "requested": false })))
}

pub(super) async fn unfollow(State(app): State<App>, me: Me, Path(other): Path<i64>) -> Result<Json<Value>> {
    if !disconnect(&app, me.id, other).await? {
        return Err(invalid("not_following", "not following"));
    }
    Ok(Json(json!({ "message": "unfollowed successfully" })))
}
