use super::naming::{Named, name_of, refused};
use crate::{
    app::App,
    platform::{
        error::{Error, Result, invalid, not_found},
        http::{Json as Body, Path},
        session::ADMIN,
    },
};
use axum::{Json, extract::State, http::StatusCode};
use serde::Serialize;
use serde_json::{Value, json};

#[derive(Serialize)]
pub(super) struct Role {
    role_id: i64,
    name: String,
}

fn role_not_found() -> Error {
    not_found("role_not_found", "role not found")
}

/// The code looks up `user` and `admin` by name, so they stay as they are.
async fn check_not_built_in(app: &App, id: i64) -> Result<()> {
    let name = sqlx::query_scalar!("SELECT name FROM roles WHERE role_id = $1", id)
        .fetch_optional(&app.write)
        .await?
        .ok_or_else(role_not_found)?;
    if name == ADMIN || name == "user" {
        return Err(invalid("role_built_in", "this role cannot be changed"));
    }
    Ok(())
}

pub(super) async fn roles(State(app): State<App>) -> Result<Json<Vec<Role>>> {
    let roles = sqlx::query_as!(Role, "SELECT role_id, name FROM roles ORDER BY role_id").fetch_all(&app.read).await?;
    Ok(Json(roles))
}

pub(super) async fn add_role(State(app): State<App>, Body(sent): Body<Named>) -> Result<(StatusCode, Json<Role>)> {
    let name = name_of(&sent.name, "role", "name", 50)?;
    let role = sqlx::query_as!(Role, "INSERT INTO roles (name) VALUES ($1) RETURNING role_id, name", name)
        .fetch_one(&app.write)
        .await
        .map_err(refused)?;
    Ok((StatusCode::CREATED, Json(role)))
}

pub(super) async fn rename_role(
    State(app): State<App>,
    Path(id): Path<i64>,
    Body(sent): Body<Named>,
) -> Result<Json<Role>> {
    let name = name_of(&sent.name, "role", "name", 50)?;
    check_not_built_in(&app, id).await?;
    let role = sqlx::query_as!(
        Role,
        "UPDATE roles SET name = $2, updated_at = now() WHERE role_id = $1 RETURNING role_id, name",
        id,
        name
    )
    .fetch_optional(&app.write)
    .await
    .map_err(refused)?
    .ok_or_else(role_not_found)?;
    Ok(Json(role))
}

pub(super) async fn delete_role(State(app): State<App>, Path(id): Path<i64>) -> Result<Json<Value>> {
    check_not_built_in(&app, id).await?;
    sqlx::query!("DELETE FROM roles WHERE role_id = $1", id).execute(&app.write).await.map_err(refused)?;
    Ok(Json(json!({ "message": "role deleted successfully" })))
}
