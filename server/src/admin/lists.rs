//! Roles, faculties, campuses, categories and report types.

use axum::{
    Json, Router,
    extract::State,
    http::StatusCode,
    routing::{get, post, put},
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use uuid::Uuid;

use super::Paged;
use crate::{
    app::App,
    core::{
        cache::{DAY, USUAL},
        error::{Error, Result, internal, invalid, not_found},
        http::{Json as Body, Page, Path, Query},
        session::ADMIN,
        text,
    },
    people::profile::Faculty,
};

const FACULTIES: &str = "faculties";
const CAMPUSES: &str = "campuses";
const CATEGORIES: &str = "categories";

/// What only admins may do. Some of it shares its address with a route that everyone reads.
pub fn admin_routes() -> Router<App> {
    Router::new()
        .route("/admin/roles", get(roles).post(add_role))
        .route("/admin/roles/{id}", put(rename_role).delete(delete_role))
        .route("/admin/faculties", get(faculties_in_use))
        .route("/admin/categories", get(categories_in_use))
        .route("/faculties", post(add_faculty))
        .route("/faculties/{id}", put(rename_faculty).delete(delete_faculty))
        .route("/categories", post(add_category))
        .route("/categories/{id}", put(rename_category).delete(delete_category))
        .route("/violations", post(add_violation))
        .route("/violations/{id}", put(change_violation).delete(delete_violation))
}

/// What people who are signed in read.
pub fn routes() -> Router<App> {
    Router::new().route("/categories", get(categories)).route("/violations", get(violations))
}

pub fn open_routes() -> Router<App> {
    Router::new().route("/faculties", get(faculties)).route("/faculty-locations", get(campuses))
}

// Rules -----------------------------------------------------------------------------------------

/// A name without the spaces around it. `what` and `field` are the words of the refusal.
fn name_of<'a>(sent: &'a str, what: &str, field: &str, most: usize) -> Result<&'a str> {
    let name = sent.trim();
    if name.is_empty() {
        return Err(invalid("name_required", format!("{what} name is required")));
    }
    if text::length(name) > most {
        return Err(invalid("name_too_long", format!("{field} must be {most} characters or less")));
    }
    Ok(name)
}

/// The two refusals an admin can cause: the name is taken, or something still points at the row.
fn refused(error: sqlx::Error) -> Error {
    match error.as_database_error().and_then(|error| error.code()).as_deref() {
        Some("23505") => invalid("name_taken", "name is already used"),
        Some("23503" | "23001") => invalid("still_in_use", "still in use"),
        _ => internal(error),
    }
}

/// Answers a change of one row, and drops the copy of its list.
async fn changed(
    app: &App,
    result: Result<sqlx::postgres::PgQueryResult, sqlx::Error>,
    missing: Error,
    copy: &str,
    message: &str,
) -> Result<Json<Value>> {
    if result.map_err(refused)?.rows_affected() == 0 {
        return Err(missing);
    }
    app.cache.forget(&[copy]).await;
    Ok(Json(json!({ "message": message })))
}

// Roles -----------------------------------------------------------------------------------------

#[derive(Serialize)]
struct Role {
    role_id: i64,
    name: String,
}

#[derive(Deserialize)]
struct Named {
    #[serde(default)]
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

async fn roles(State(app): State<App>) -> Result<Json<Vec<Role>>> {
    let roles = sqlx::query_as!(Role, "SELECT role_id, name FROM roles ORDER BY role_id").fetch_all(&app.read).await?;
    Ok(Json(roles))
}

async fn add_role(State(app): State<App>, Body(sent): Body<Named>) -> Result<(StatusCode, Json<Role>)> {
    let name = name_of(&sent.name, "role", "name", 50)?;
    let role = sqlx::query_as!(Role, "INSERT INTO roles (name) VALUES ($1) RETURNING role_id, name", name)
        .fetch_one(&app.write)
        .await
        .map_err(refused)?;
    Ok((StatusCode::CREATED, Json(role)))
}

async fn rename_role(State(app): State<App>, Path(id): Path<i64>, Body(sent): Body<Named>) -> Result<Json<Role>> {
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

async fn delete_role(State(app): State<App>, Path(id): Path<i64>) -> Result<Json<Value>> {
    check_not_built_in(&app, id).await?;
    sqlx::query!("DELETE FROM roles WHERE role_id = $1", id).execute(&app.write).await.map_err(refused)?;
    Ok(Json(json!({ "message": "role deleted successfully" })))
}

// Faculties -------------------------------------------------------------------------------------

#[derive(Deserialize)]
struct NewFaculty {
    #[serde(default)]
    faculty_name: String,
}

fn faculty_not_found() -> Error {
    not_found("faculty_not_found", "faculty not found")
}

async fn faculties(State(app): State<App>, page: Page) -> Result<Json<Paged<Value>>> {
    let all: Vec<(i64, String)> = app
        .cache
        .or_read(FACULTIES, DAY, async || {
            let rows = sqlx::query!("SELECT faculty_id, faculty_name FROM faculties ORDER BY faculty_name")
                .fetch_all(&app.read)
                .await?;
            Ok::<_, Error>(rows.into_iter().map(|row| (row.faculty_id, row.faculty_name)).collect())
        })
        .await?;
    let total = all.len() as i64;
    let shown = all
        .into_iter()
        .skip(page.offset() as usize)
        .take(page.limit as usize)
        .map(|(id, name)| json!(Faculty { faculty_id: id, faculty_name: name }))
        .collect();
    Ok(Json(Paged::new(shown, total, &page)))
}

async fn faculties_in_use(State(app): State<App>) -> Result<Json<Value>> {
    let rows = sqlx::query!(
        r#"SELECT f.faculty_id, f.faculty_name,
            (SELECT count(*) FROM users u WHERE u.faculty_id = f.faculty_id) AS "students!"
        FROM faculties f ORDER BY f.faculty_name"#
    )
    .fetch_all(&app.read)
    .await?;
    let data: Vec<Value> = rows
        .into_iter()
        .map(|row| {
            json!({ "faculty_id": row.faculty_id, "faculty_name": row.faculty_name, "student_count": row.students })
        })
        .collect();
    Ok(Json(json!({ "data": data })))
}

fn faculty_name(sent: &NewFaculty) -> Result<&str> {
    name_of(&sent.faculty_name, "faculty", "facultyName", 100)
}

async fn add_faculty(State(app): State<App>, Body(sent): Body<NewFaculty>) -> Result<(StatusCode, Json<Value>)> {
    let name = faculty_name(&sent)?;
    sqlx::query!("INSERT INTO faculties (faculty_name) VALUES ($1)", name)
        .execute(&app.write)
        .await
        .map_err(refused)?;
    app.cache.forget(&[FACULTIES]).await;
    Ok((StatusCode::CREATED, Json(json!({ "message": "faculty created successfully" }))))
}

/// Copies of people show the old name until they end, a few minutes later.
async fn rename_faculty(
    State(app): State<App>,
    Path(id): Path<i64>,
    Body(sent): Body<NewFaculty>,
) -> Result<Json<Value>> {
    let name = faculty_name(&sent)?;
    let result = sqlx::query!("UPDATE faculties SET faculty_name = $2 WHERE faculty_id = $1", id, name)
        .execute(&app.write)
        .await;
    changed(&app, result, faculty_not_found(), FACULTIES, "faculty updated successfully").await
}

async fn delete_faculty(State(app): State<App>, Path(id): Path<i64>) -> Result<Json<Value>> {
    let result = sqlx::query!("DELETE FROM faculties WHERE faculty_id = $1", id).execute(&app.write).await;
    changed(&app, result, faculty_not_found(), FACULTIES, "faculty deleted successfully").await
}

// Campuses --------------------------------------------------------------------------------------

#[derive(Serialize, Deserialize)]
struct Campus {
    id: i64,
    name: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    address: String,
    region: String,
    is_all_regions: bool,
}

#[derive(Deserialize)]
struct Which {
    #[serde(default)]
    include_all: String,
}

/// "All regions" is only for events, so the sign-up page does not ask for it.
async fn campuses(State(app): State<App>, Query(which): Query<Which>) -> Result<Json<Value>> {
    let mut all: Vec<Campus> = app
        .cache
        .or_read(CAMPUSES, USUAL, async || {
            let rows = sqlx::query_as!(
                Campus,
                "SELECT id, name, address, region, is_all_regions FROM faculty_locations
                ORDER BY sort_order, region, name"
            )
            .fetch_all(&app.read)
            .await?;
            Ok::<_, Error>(rows)
        })
        .await?;
    if which.include_all != "true" {
        all.retain(|campus| !campus.is_all_regions);
    }
    Ok(Json(json!({ "data": all })))
}

// Categories ------------------------------------------------------------------------------------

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
        .or_read(CATEGORIES, DAY, async || {
            let rows =
                sqlx::query_as!(Category, "SELECT id, name FROM categories ORDER BY name").fetch_all(&app.read).await?;
            Ok(rows)
        })
        .await
}

async fn categories(State(app): State<App>) -> Result<Json<Value>> {
    Ok(Json(json!({ "data": all_categories(&app).await? })))
}

async fn categories_in_use(State(app): State<App>) -> Result<Json<Value>> {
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

async fn add_category(State(app): State<App>, Body(sent): Body<Named>) -> Result<(StatusCode, Json<Value>)> {
    let name = name_of(&sent.name, "category", "name", 100)?;
    sqlx::query!("INSERT INTO categories (name) VALUES ($1)", name).execute(&app.write).await.map_err(refused)?;
    app.cache.forget(&[CATEGORIES]).await;
    Ok((StatusCode::CREATED, Json(json!({ "message": "category created successfully" }))))
}

async fn rename_category(State(app): State<App>, Path(id): Path<Uuid>, Body(sent): Body<Named>) -> Result<Json<Value>> {
    let name = name_of(&sent.name, "category", "name", 100)?;
    let result = sqlx::query!("UPDATE categories SET name = $2 WHERE id = $1", id, name).execute(&app.write).await;
    changed(&app, result, category_not_found(), CATEGORIES, "category updated successfully").await
}

async fn delete_category(State(app): State<App>, Path(id): Path<Uuid>) -> Result<Json<Value>> {
    let result = sqlx::query!("DELETE FROM categories WHERE id = $1", id).execute(&app.write).await;
    changed(&app, result, category_not_found(), CATEGORIES, "category deleted successfully").await
}

// Report types ----------------------------------------------------------------------------------

#[derive(Serialize)]
struct Violation {
    id: Uuid,
    name: String,
    description: String,
}

#[derive(Deserialize)]
struct NewViolation {
    #[serde(default)]
    name: String,
    #[serde(default)]
    description: String,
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

async fn violations(State(app): State<App>) -> Result<Json<Value>> {
    let all = sqlx::query_as!(Violation, "SELECT id, name, description FROM violations ORDER BY name")
        .fetch_all(&app.read)
        .await?;
    Ok(Json(json!({ "data": all })))
}

async fn add_violation(State(app): State<App>, Body(sent): Body<NewViolation>) -> Result<(StatusCode, Json<Value>)> {
    let (name, description) = sent.checked()?;
    sqlx::query!("INSERT INTO violations (name, description) VALUES ($1, $2)", name, description)
        .execute(&app.write)
        .await
        .map_err(refused)?;
    Ok((StatusCode::CREATED, Json(json!({ "message": "violation created successfully" }))))
}

async fn change_violation(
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

async fn delete_violation(State(app): State<App>, Path(id): Path<Uuid>) -> Result<Json<Value>> {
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
    fn names_are_trimmed_and_limited() {
        assert_eq!(name_of("  Arts ", "category", "name", 100).unwrap(), "Arts");
        assert_eq!(name_of("  ", "role", "name", 50).unwrap_err().message, "role name is required");
        assert!(name_of(&"é".repeat(50), "role", "name", 50).is_ok());
        assert!(name_of(&"a".repeat(51), "role", "name", 50).unwrap_err().is("name_too_long"));
        let empty = NewViolation { name: "Spam".into(), description: " ".into() };
        assert!(empty.checked().unwrap_err().is("description_required"));
    }
}
