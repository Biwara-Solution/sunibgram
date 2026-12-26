use super::{person::user_not_found, privacy};
use crate::{
    app::App,
    platform::{
        error::Result,
        http::{Me, Path},
        text,
    },
};
use axum::{Json, extract::State};
use serde_json::{Value, json};

pub(super) async fn username_history(State(app): State<App>, me: Me, Path(user): Path<i64>) -> Result<Json<Value>> {
    let tie = privacy::tie(&app, me.id, user).await?;
    if tie.blocked {
        return Err(user_not_found());
    }
    let changes = sqlx::query!(
        "SELECT old_value, new_value, changed_at FROM profile_field_changes
        WHERE user_id = $1 AND field = 'username' ORDER BY changed_at DESC",
        user
    )
    .fetch_all(&app.read)
    .await?;
    let changes: Vec<Value> = changes
        .into_iter()
        .map(|change| {
            json!({
                "old_username": change.old_value,
                "new_username": change.new_value,
                "changed_at": text::time(change.changed_at),
            })
        })
        .collect();
    Ok(Json(json!({ "count": changes.len(), "changes": changes })))
}
