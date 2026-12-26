use super::naming::{Named, changed, name_of, refused};
use crate::{
    app::App,
    platform::{
        cache::USUAL,
        error::{Error, Result, not_found},
        http::{Json as Body, Path},
    },
};
use axum::{Json, extract::State, http::StatusCode};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use uuid::Uuid;

const CATEGORIES: &str = "categories";

#[derive(Serialize, Deserialize)]
struct Category {
    id: Uuid,
    name: String,
}

fn category_not_found() -> Error {
    not_found("category_not_found", "category not found")
}

async fn all_categories(app: &App) -> Result<Vec<Category>> {
    app.cache
        .or_read(CATEGORIES, USUAL, async || {
            let rows =
                sqlx::query_as!(Category, "SELECT id, name FROM categories ORDER BY name").fetch_all(&app.read).await?;
            Ok(rows)
        })
        .await
}

pub(super) async fn categories(State(app): State<App>) -> Result<Json<Value>> {
    Ok(Json(json!({ "data": all_categories(&app).await? })))
}

pub(super) async fn categories_in_use(State(app): State<App>) -> Result<Json<Value>> {
    let rows = sqlx::query!(
        r#"SELECT c.id, c.name,
            (SELECT count(*) FROM communities m WHERE m.category_id = c.id) AS "communities!"
        FROM categories c ORDER BY c.name"#
    )
    .fetch_all(&app.read)
    .await?;
    let data: Vec<Value> = rows
        .into_iter()
        .map(|row| json!({ "id": row.id, "name": row.name, "community_count": row.communities }))
        .collect();
    Ok(Json(json!({ "data": data })))
}

pub(super) async fn add_category(State(app): State<App>, Body(sent): Body<Named>) -> Result<(StatusCode, Json<Value>)> {
    let name = name_of(&sent.name, "category", "name", 100)?;
    sqlx::query!("INSERT INTO categories (name) VALUES ($1)", name).execute(&app.write).await.map_err(refused)?;
    app.cache.forget(&[CATEGORIES]).await;
    Ok((StatusCode::CREATED, Json(json!({ "message": "category created successfully" }))))
}

pub(super) async fn rename_category(
    State(app): State<App>,
    Path(id): Path<Uuid>,
    Body(sent): Body<Named>,
) -> Result<Json<Value>> {
    let name = name_of(&sent.name, "category", "name", 100)?;
    let result = sqlx::query!("UPDATE categories SET name = $2 WHERE id = $1", id, name).execute(&app.write).await;
    changed(&app, result, category_not_found(), CATEGORIES, "category updated successfully").await
}

pub(super) async fn delete_category(State(app): State<App>, Path(id): Path<Uuid>) -> Result<Json<Value>> {
    let result = sqlx::query!("DELETE FROM categories WHERE id = $1", id).execute(&app.write).await;
    changed(&app, result, category_not_found(), CATEGORIES, "category deleted successfully").await
}
