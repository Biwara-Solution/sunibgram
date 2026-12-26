use super::{
    event::{Item, event_not_found},
    form::{Fields, Input, Stored, campuses, document_required, saved, store},
};
use crate::{
    app::App,
    features::posts,
    platform::{
        error::{Result, forbidden, invalid},
        http::{Form, Me, Path},
    },
};
use axum::{Json, extract::State};
use chrono::Utc;
use uuid::Uuid;

pub(super) async fn update(State(app): State<App>, me: Me, Path(id): Path<Uuid>, form: Form) -> Result<Json<Item>> {
    let fields = Fields::read(&form)?;
    let event = sqlx::query!("SELECT user_id, status, end_time, document_object_name FROM events WHERE id = $1", id)
        .fetch_optional(&app.write)
        .await?
        .ok_or_else(event_not_found)?;
    if event.user_id != me.id {
        return Err(forbidden("not_your_event", "forbidden"));
    }
    if event.end_time < Utc::now() || !matches!(event.status.as_str(), "pending" | "revision" | "approved") {
        return Err(invalid("event_closed", "event can no longer be edited"));
    }
    let input = fields.check(Utc::now())?;
    if input.kind == "official" && event.document_object_name.is_empty() && form.file("document").is_none() {
        return Err(document_required());
    }
    // None keeps the campuses as they are.
    let campuses = campuses(&app, &form).await?;
    let stored = store(&app, &form).await?;
    let clear_banner = form.text("clear_banner") == "true";
    if let Err(error) = change(&app, id, &event.status, &input, &campuses, &stored, clear_banner).await {
        app.files.drop(&stored.files()).await;
        return Err(error);
    }
    // The posts of the event show its name.
    posts::forget(&app, &posts::newest_of_event(&app, id).await.unwrap_or_default()).await;
    saved(&app, me.id, id).await
}

pub(super) async fn change(
    app: &App,
    id: Uuid,
    status: &str,
    input: &Input,
    campuses: &[i64],
    stored: &Stored,
    clear_banner: bool,
) -> Result<()> {
    let banner = stored.banner.clone().or_else(|| clear_banner.then(String::new));
    let (object, name) = stored.document.clone().unzip();
    let mut change = app.write.begin().await?;
    // What an admin approved or asked to change is checked again. Only an approved unofficial event that
    // stays unofficial stays open.
    let changed = sqlx::query!(
        "UPDATE events SET title = $3, description = $4, location = $5, type = $6, start_time = $7, end_time = $8,
            status = CASE WHEN status = 'approved' AND type = 'unofficial' AND $12
                THEN status ELSE 'pending' END,
            banner_object_name = COALESCE($9, banner_object_name),
            document_object_name = COALESCE($10, document_object_name),
            document_name = COALESCE($11, document_name),
            updated_at = now()
        WHERE id = $1 AND status = $2",
        id,
        status,
        input.title,
        input.description,
        input.location,
        input.kind,
        input.start,
        input.end,
        banner,
        object,
        name,
        input.kind == "unofficial"
    )
    .execute(&mut *change)
    .await?;
    if changed.rows_affected() == 0 {
        return Err(invalid("event_changed", "the event changed while you were editing, open it again"));
    }
    if !campuses.is_empty() {
        sqlx::query!("DELETE FROM event_faculty_locations WHERE event_id = $1", id).execute(&mut *change).await?;
        sqlx::query!(
            "INSERT INTO event_faculty_locations (event_id, faculty_location_id) SELECT $1, unnest($2::bigint[])",
            id,
            campuses
        )
        .execute(&mut *change)
        .await?;
    }
    change.commit().await?;
    Ok(())
}
