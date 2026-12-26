use super::{
    comment::{comment_not_found, row},
    event::access,
};
use crate::{
    app::App,
    platform::{
        error::{Result, forbidden},
        http::{Me, Path},
    },
};
use axum::{Json, extract::State};
use serde_json::{Value, json};

pub(super) async fn delete(
    State(app): State<App>,
    me: Me,
    Path((event, comment)): Path<(i64, i64)>,
) -> Result<Json<Value>> {
    let found = row(&app, event, comment).await?.ok_or_else(comment_not_found)?;
    let access = access(&app, event, me.id).await?;
    if !access.admin && found.user_id != me.id {
        return Err(forbidden("not_yours", "forbidden: you cannot delete this comment"));
    }
    let mut change = app.write.begin().await?;
    // The link from the event to a pinned comment empties itself.
    let gone =
        sqlx::query!("DELETE FROM community_event_comments WHERE id = $1", comment).execute(&mut *change).await?;
    if gone.rows_affected() > 0 {
        sqlx::query!("UPDATE community_events SET comment_count = GREATEST(comment_count - 1, 0) WHERE id = $1", event)
            .execute(&mut *change)
            .await?;
    }
    change.commit().await?;
    Ok(Json(json!({ "message": "comment deleted successfully" })))
}
