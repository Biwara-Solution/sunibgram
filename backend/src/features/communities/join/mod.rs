use super::{
    community::{changed_for, lock},
    member::{add_member, already_member, find_member, is_banned, keep_an_admin, member_not_found, remove_member},
};
use crate::{
    app::App,
    features::posts::create_post::banned,
    platform::{
        error::{Result, invalid},
        http::{Me, Path, done},
    },
};
use axum::{Json, extract::State};
use serde_json::Value;

pub(super) async fn join(State(app): State<App>, me: Me, Path(id): Path<i64>) -> Result<Json<Value>> {
    let mut change = app.write.begin().await?;
    let public = lock(&mut change, id).await?;
    if find_member(&mut change, id, me.id).await?.is_some() {
        return Err(already_member());
    }
    if !public {
        return Err(invalid("community_private", "community is private, send a join request instead"));
    }
    if is_banned(&mut change, id, me.id).await? {
        return Err(banned());
    }
    add_member(&mut change, id, me.id).await?;
    change.commit().await?;
    changed_for(&app, me.id).await;
    done("joined community successfully")
}

pub(super) async fn leave(State(app): State<App>, me: Me, Path(id): Path<i64>) -> Result<Json<Value>> {
    let mut change = app.write.begin().await?;
    lock(&mut change, id).await?;
    keep_an_admin(&mut change, id, me.id).await?;
    if !remove_member(&mut change, id, me.id).await? {
        return Err(member_not_found());
    }
    change.commit().await?;
    changed_for(&app, me.id).await;
    done("left community successfully")
}
