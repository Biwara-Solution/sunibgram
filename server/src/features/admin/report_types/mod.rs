use super::naming::{name_of, refused};
use crate::{
    app::App,
    platform::{
        error::{Error, Result, invalid, not_found},
        http::{Json as Body, Path},
        text,
    },
};
use axum::{Json, extract::State, http::StatusCode};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use uuid::Uuid;

#[derive(Serialize)]
struct Violation {
    id: Uuid,
    name: String,
    description: String,
}

#[derive(Deserialize)]
pub(super) struct NewViolation {
    #[serde(default)]
    pub(super) name: String,
    #[serde(default)]
    pub(super) description: String,
}

impl NewViolation {
    fn checked(&self) -> Result<(&str, &str)> {
        let name = name_of(&self.name, "violation", "name", 100)?;
        let description = self.description.trim();
        if description.is_empty() {
            return Err(invalid("description_required", "violation description is required"));
        }
        if text::length(description) > 2000 {
            return Err(invalid("description_too_long", "description must be 2000 characters or less"));
        }
        Ok((name, description))
    }
}

fn violation_not_found() -> Error {
    not_found("violation_not_found", "violation not found")
}

pub(super) async fn violations(State(app): State<App>) -> Result<Json<Value>> {
    let all = sqlx::query_as!(Violation, "SELECT id, name, description FROM violations ORDER BY name")
        .fetch_all(&app.read)
        .await?;
    Ok(Json(json!({ "data": all })))
}

pub(super) async fn add_violation(
    State(app): State<App>,
    Body(sent): Body<NewViolation>,
) -> Result<(StatusCode, Json<Value>)> {
    let (name, description) = sent.checked()?;
    sqlx::query!("INSERT INTO violations (name, description) VALUES ($1, $2)", name, description)
        .execute(&app.write)
        .await
        .map_err(refused)?;
    Ok((StatusCode::CREATED, Json(json!({ "message": "violation created successfully" }))))
}

pub(super) async fn change_violation(
    State(app): State<App>,
    Path(id): Path<Uuid>,
    Body(sent): Body<NewViolation>,
) -> Result<Json<Value>> {
    let (name, description) = sent.checked()?;
    let result = sqlx::query!(
        "UPDATE violations SET name = $2, description = $3, updated_at = now() WHERE id = $1",
        id,
        name,
        description
    )
    .execute(&app.write)
    .await
    .map_err(refused)?;
    if result.rows_affected() == 0 {
        return Err(violation_not_found());
    }
    Ok(Json(json!({ "message": "violation updated successfully" })))
}

pub(super) async fn delete_violation(State(app): State<App>, Path(id): Path<Uuid>) -> Result<Json<Value>> {
    let result = sqlx::query!("DELETE FROM violations WHERE id = $1", id).execute(&app.write).await.map_err(refused)?;
    if result.rows_affected() == 0 {
        return Err(violation_not_found());
    }
    Ok(Json(json!({ "message": "violation deleted successfully" })))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_report_type_needs_a_description() {
        let empty = NewViolation { name: "Spam".into(), description: " ".into() };
        assert!(empty.checked().unwrap_err().is("description_required"));
    }
}
