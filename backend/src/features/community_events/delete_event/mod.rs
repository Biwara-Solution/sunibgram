use super::event::{access, only_admins};
use crate::{
    app::App,
    platform::{
        error::Result,
        http::{Me, Path},
    },
};
use axum::{Json, extract::State};
use serde_json::{Value, json};

pub(super) async fn delete(State(app): State<App>, me: Me, Path(id): Path<i64>) -> Result<Json<Value>> {
    let community = access(&app, id, me.id).await?.community_id;
    only_admins(&app, community, me.id, "forbidden: only community admins can delete events").await?;
    sqlx::query!(
        "WITH gone AS (DELETE FROM community_events WHERE id = $1 RETURNING title)
        INSERT INTO deletions (kind, name, actor_user_id) SELECT 'community_event', title, $2 FROM gone",
        id,
        me.id
    )
    .execute(&app.write)
    .await?;
    Ok(Json(json!({ "message": "event deleted successfully" })))
}
