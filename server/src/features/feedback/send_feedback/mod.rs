use super::rules::{PHOTOS_MOST, check_body, check_type};
use crate::{
    app::App,
    platform::{
        error::{Error, Result},
        files::{Place, check_image},
        http::{Form, Me},
    },
};
use axum::{Json, extract::State, http::StatusCode};
use serde_json::{Value, json};

pub(super) async fn send(State(app): State<App>, me: Me, form: Form) -> Result<(StatusCode, Json<Value>)> {
    let files = form.files("files");
    if files.len() > PHOTOS_MOST {
        return Err(Error::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "too_many_files",
            format!("feedback can have at most {PHOTOS_MOST} media items"),
        ));
    }
    let kind = form.text("type");
    check_type(kind)?;
    let body = check_body(form.text("body"))?;
    files.iter().try_for_each(check_image)?;
    let photos = app.files.store_all(Place::Feedback, &files).await?;
    let save = async {
        let mut change = app.write.begin().await?;
        let id = sqlx::query_scalar!(
            "INSERT INTO feedbacks (user_id, type, body) VALUES ($1, $2, $3) RETURNING id",
            me.id,
            kind,
            body
        )
        .fetch_one(&mut *change)
        .await?;
        sqlx::query!(
            "INSERT INTO feedback_media (feedback_id, object_name)
            SELECT $1, name FROM unnest($2::text[]) WITH ORDINALITY AS file (name, place) ORDER BY place",
            id,
            &photos
        )
        .execute(&mut *change)
        .await?;
        change.commit().await
    };
    if let Err(error) = save.await {
        app.files.drop(&photos).await;
        return Err(error.into());
    }
    Ok((StatusCode::CREATED, Json(json!({ "message": "feedback created successfully" }))))
}
