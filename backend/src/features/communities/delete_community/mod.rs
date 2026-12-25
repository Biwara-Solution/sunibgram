use super::community::{changed_for, lock, require_admin};
use crate::{
    app::App,
    features::posts,
    platform::{
        error::Result,
        http::{Me, Path},
    },
};
use axum::{Json, extract::State};
use serde_json::{Value, json};

/// The members, events and posts go with the community, through the links of the tables.
pub(super) async fn delete(State(app): State<App>, me: Me, Path(id): Path<i64>) -> Result<Json<Value>> {
    require_admin(&mut *app.write.acquire().await?, id, me.id).await?;
    let newest = posts::newest_in_community(&app, id).await?;
    let mut change = app.write.begin().await?;
    lock(&mut change, id).await?;
    require_admin(&mut change, id, me.id).await?;
    sqlx::query!(
        "WITH gone AS (DELETE FROM communities WHERE community_id = $1 RETURNING name)
        INSERT INTO deletions (kind, name, actor_user_id) SELECT 'community', name, $2 FROM gone",
        id,
        me.id
    )
    .execute(&mut *change)
    .await?;
    change.commit().await?;
    posts::forget(&app, &newest).await;
    changed_for(&app, me.id).await;
    Ok(Json(json!({ "message": "community deleted successfully" })))
}
