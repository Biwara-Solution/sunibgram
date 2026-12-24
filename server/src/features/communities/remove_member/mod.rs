use super::{
    community::{changed_for, lock},
    member::{check_can_manage, remove_member},
};
use crate::{
    app::App,
    platform::{
        error::Result,
        http::{Me, Path, done},
    },
};
use axum::{Json, extract::State};
use serde_json::Value;

pub(super) async fn remove(State(app): State<App>, me: Me, Path((id, user)): Path<(i64, i64)>) -> Result<Json<Value>> {
    let mut change = app.write.begin().await?;
    lock(&mut change, id).await?;
    check_can_manage(&mut change, id, me.id, user).await?;
    remove_member(&mut change, id, user).await?;
    change.commit().await?;
    changed_for(&app, user).await;
    done("member removed successfully")
}
