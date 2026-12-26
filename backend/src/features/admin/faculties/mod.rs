use super::{
    naming::{changed, name_of, refused},
    paged::Paged,
};
use crate::{
    app::App,
    features::people::{self, show_profile::Faculty},
    platform::{
        cache::USUAL,
        error::{Error, Result, not_found},
        http::{Json as Body, Page, Path},
    },
};
use axum::{Json, extract::State, http::StatusCode};
use serde::Deserialize;
use serde_json::{Value, json};

const FACULTIES: &str = "faculties";

#[derive(Deserialize)]
pub(super) struct NewFaculty {
    #[serde(default)]
    faculty_name: String,
}

fn faculty_not_found() -> Error {
    not_found("faculty_not_found", "faculty not found")
}

pub(super) async fn faculties(State(app): State<App>, page: Page) -> Result<Json<Paged<Value>>> {
    let all: Vec<(i64, String)> = app
        .cache
        .or_read(FACULTIES, USUAL, async || {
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

pub(super) async fn faculties_in_use(State(app): State<App>) -> Result<Json<Value>> {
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

pub(super) async fn add_faculty(
    State(app): State<App>,
    Body(sent): Body<NewFaculty>,
) -> Result<(StatusCode, Json<Value>)> {
    let name = faculty_name(&sent)?;
    sqlx::query!("INSERT INTO faculties (faculty_name) VALUES ($1)", name)
        .execute(&app.write)
        .await
        .map_err(refused)?;
    app.cache.forget(&[FACULTIES]).await;
    Ok((StatusCode::CREATED, Json(json!({ "message": "faculty created successfully" }))))
}

pub(super) async fn rename_faculty(
    State(app): State<App>,
    Path(id): Path<i64>,
    Body(sent): Body<NewFaculty>,
) -> Result<Json<Value>> {
    let name = faculty_name(&sent)?;
    let result = sqlx::query!("UPDATE faculties SET faculty_name = $2 WHERE faculty_id = $1", id, name)
        .execute(&app.write)
        .await;
    let answer = changed(&app, result, faculty_not_found(), FACULTIES, "faculty updated successfully").await?;
    // The name is saved. Without this list the old one shows for some minutes.
    let students = sqlx::query_scalar!("SELECT user_id FROM users WHERE faculty_id = $1", id).fetch_all(&app.write);
    people::forget(&app, &students.await.unwrap_or_default()).await;
    Ok(answer)
}

pub(super) async fn delete_faculty(State(app): State<App>, Path(id): Path<i64>) -> Result<Json<Value>> {
    let result = sqlx::query!("DELETE FROM faculties WHERE faculty_id = $1", id).execute(&app.write).await;
    changed(&app, result, faculty_not_found(), FACULTIES, "faculty deleted successfully").await
}
