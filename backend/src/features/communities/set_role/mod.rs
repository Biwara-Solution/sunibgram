use super::{
    community::lock,
    member::{ADMIN, MEMBER, check_can_manage, find_member, keep_an_admin, not_allowed},
};
use crate::{
    app::App,
    platform::{
        error::{Result, invalid},
        http::{Json as Body, Me, Path, done},
    },
};
use axum::{Json, extract::State};
use serde::Deserialize;
use serde_json::Value;

#[derive(Deserialize)]
pub(super) struct NewRole {
    #[serde(default)]
    role: String,
}

pub(super) async fn set_role(
    State(app): State<App>,
    me: Me,
    Path((id, user)): Path<(i64, i64)>,
    Body(wish): Body<NewRole>,
) -> Result<Json<Value>> {
    match wish.role.as_str() {
        ADMIN | MEMBER => {}
        "" => return Err(invalid("bad_request", "role is required")),
        _ => return Err(invalid("bad_request", "invalid role")),
    }
    let mut change = app.write.begin().await?;
    lock(&mut change, id).await?;
    if user == me.id {
        // Everyone may step down. Nobody makes themselves an admin.
        if !find_member(&mut change, id, me.id).await?.is_some_and(|member| member.admin) {
            return Err(not_allowed());
        }
    } else {
        check_can_manage(&mut change, id, me.id, user).await?;
    }
    if wish.role == MEMBER {
        keep_an_admin(&mut change, id, user).await?;
    }
    sqlx::query!(
        "UPDATE community_members SET role = $3::varchar,
            admin_since = CASE WHEN $3::varchar = 'ADMIN' THEN COALESCE(admin_since, now()) END
        WHERE community_id = $1 AND user_id = $2",
        id,
        user,
        wish.role
    )
    .execute(&mut *change)
    .await?;
    change.commit().await?;
    done("role updated successfully")
}
