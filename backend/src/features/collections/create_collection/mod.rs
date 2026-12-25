use super::collection::{MOST, Sent, name_refused};
use crate::{
    app::App,
    platform::{
        error::{Result, invalid},
        http::{Json as Body, Me},
    },
};
use axum::{Json, extract::State, http::StatusCode};
use serde_json::{Value, json};

pub(super) async fn create(
    State(app): State<App>,
    me: Me,
    Body(sent): Body<Sent>,
) -> Result<(StatusCode, Json<Value>)> {
    let name = sent.checked()?;
    let mut change = app.write.begin().await?;
    // Locks the person, so two requests at once cannot both take the last place.
    sqlx::query!("SELECT user_id FROM users WHERE user_id = $1 FOR NO KEY UPDATE", me.id)
        .fetch_optional(&mut *change)
        .await?;
    let count =
        sqlx::query_scalar!(r#"SELECT count(*) AS "count!" FROM bookmark_collections WHERE user_id = $1"#, me.id)
            .fetch_one(&mut *change)
            .await?;
    if count >= MOST {
        return Err(invalid("collection_limit", "collection limit reached"));
    }
    let id = sqlx::query_scalar!(
        "INSERT INTO bookmark_collections (user_id, name, description) VALUES ($1, $2, $3) RETURNING id",
        me.id,
        name,
        sent.description.as_deref().unwrap_or_default()
    )
    .fetch_one(&mut *change)
    .await
    .map_err(name_refused)?;
    change.commit().await?;
    Ok((StatusCode::CREATED, Json(json!({ "collection_id": id }))))
}
