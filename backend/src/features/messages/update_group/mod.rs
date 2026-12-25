use super::room::{check_group, group_seat, room_changed, room_not_found};
use crate::{
    app::App,
    platform::{
        error::Result,
        files::Place,
        http::{Form, Me, Path, done},
    },
};
use axum::{Json, extract::State};
use serde_json::Value;

/// A form, so a photo can come with the name and description.
pub(super) async fn update_group(
    State(app): State<App>,
    me: Me,
    Path(room): Path<i64>,
    form: Form,
) -> Result<Json<Value>> {
    group_seat(&app, me.id, room).await?;
    let (name, description) = check_group(form.text("name"), form.text("description"))?;
    let avatar = match form.file("avatar") {
        Some(file) => Some(app.files.store_image(Place::GroupAvatar, file).await?),
        None => None,
    };
    let saved = sqlx::query!(
        "UPDATE chat_rooms SET name = $2, description = $3,
            avatar_object_name = COALESCE($4, avatar_object_name), updated_at = now()
        WHERE room_id = $1",
        room,
        name,
        description,
        avatar
    )
    .execute(&app.write)
    .await;
    if !saved.as_ref().is_ok_and(|saved| saved.rows_affected() > 0) {
        app.files.drop(avatar.as_slice()).await;
        saved?;
        return Err(room_not_found());
    }
    room_changed(&app, room).await;
    done("group updated successfully")
}
