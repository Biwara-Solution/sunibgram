use super::form::{Fields, Input, Stored, campuses, document_required, saved, store};
use crate::{
    app::App,
    platform::{
        error::{Result, invalid},
        http::{Form, Me},
    },
};
use axum::{Json, extract::State, http::StatusCode};
use chrono::Utc;
use serde_json::{Value, json};
use uuid::Uuid;

pub(super) async fn create(State(app): State<App>, me: Me, form: Form) -> Result<(StatusCode, Json<Value>)> {
    let input = Fields::read(&form)?.check(Utc::now())?;
    if input.kind == "official" && form.file("document").is_none() {
        return Err(document_required());
    }
    let campuses = campuses(&app, &form).await?;
    if campuses.is_empty() {
        return Err(invalid("region_required", "at least one audience region is required"));
    }
    let stored = store(&app, &form).await?;
    let id = match insert(&app, me.id, &input, &campuses, &stored).await {
        Ok(id) => id,
        Err(error) => {
            app.files.drop(&stored.files()).await;
            return Err(error);
        }
    };
    // The event is saved. An error now would make the person make it again.
    let answer = match saved(&app, me.id, id).await {
        Ok(Json(event)) => serde_json::to_value(event)?,
        Err(_) => json!({ "id": id }),
    };
    Ok((StatusCode::CREATED, Json(answer)))
}

async fn insert(app: &App, me: i64, input: &Input, campuses: &[i64], stored: &Stored) -> Result<Uuid> {
    let (object, name) = stored.document.clone().unwrap_or_default();
    let mut change = app.write.begin().await?;
    let id = sqlx::query_scalar!(
        "INSERT INTO events (user_id, title, description, location, type, status, start_time, end_time,
            banner_object_name, document_object_name, document_name)
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
        RETURNING id",
        me,
        input.title,
        input.description,
        input.location,
        input.kind,
        // An official event waits for an admin. Another one is open at once.
        if input.kind == "official" { "pending" } else { "approved" },
        input.start,
        input.end,
        stored.banner.as_deref().unwrap_or_default(),
        object,
        name
    )
    .fetch_one(&mut *change)
    .await?;
    sqlx::query!(
        "INSERT INTO event_faculty_locations (event_id, faculty_location_id) SELECT $1, unnest($2::bigint[])",
        id,
        campuses
    )
    .execute(&mut *change)
    .await?;
    change.commit().await?;
    Ok(id)
}
