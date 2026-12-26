use super::collection::{Sent, name_refused, own};
use crate::{
    app::App,
    platform::{
        error::Result,
        http::{Json as Body, Me, Path, done},
    },
};
use axum::{Json, extract::State};
use serde_json::Value;

pub(super) async fn change(
    State(app): State<App>,
    me: Me,
    Path(id): Path<i64>,
    Body(sent): Body<Sent>,
) -> Result<Json<Value>> {
    own(&app, me.id, id).await?;
    let name = sent.checked()?;
    sqlx::query!(
        "UPDATE bookmark_collections SET name = $3, description = $4, updated_at = now()
        WHERE id = $1 AND user_id = $2",
        id,
        me.id,
        name,
        sent.description.as_deref().unwrap_or_default()
    )
    .execute(&app.write)
    .await
    .map_err(name_refused)?;
    done("collection updated successfully")
}
