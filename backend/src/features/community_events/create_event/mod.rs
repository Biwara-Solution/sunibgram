use super::{
    event::only_admins,
    form::{check_invited, invite, read_fields},
    show_event::detail,
};
use crate::{
    app::App,
    features::{
        activity::{self, kind::Kind},
        communities::community::{lock, require_admin},
    },
    platform::{
        error::{Error, Result},
        files::{Place, check_image},
        http::{Form, Me, Path},
    },
};
use axum::{
    Json,
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde_json::json;

pub(super) async fn create(State(app): State<App>, me: Me, Path(community): Path<i64>, form: Form) -> Result<Response> {
    let fields = read_fields(&form)?;
    only_admins(&app, community, me.id, "forbidden: only community admins can create events").await?;
    let banner = form.file("banner");
    banner.map(check_image).transpose()?;
    let banner = match banner {
        Some(file) => app.files.store(Place::CommunityEventBanner, file).await?,
        None => String::new(),
    };
    let invited = fields.invited.as_deref().unwrap_or_default();
    let saving = async {
        let mut change = app.write.begin().await?;
        let public = lock(&mut change, community).await?;
        require_admin(&mut change, community, me.id).await?;
        check_invited(&mut change, community, public, invited).await?;
        let id = sqlx::query_scalar!(
            "INSERT INTO community_events
                (community_id, created_by_user_id, title, description, location, start_time, end_time, banner_object_name)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8) RETURNING id",
            community,
            me.id,
            fields.title,
            fields.description,
            fields.location,
            fields.start,
            fields.end,
            banner
        )
        .fetch_one(&mut *change)
        .await?;
        let added = invite(&mut change, id, invited).await?;
        change.commit().await?;
        Ok::<(i64, Vec<i64>), Error>((id, added))
    };
    let (id, added) = match saving.await {
        Ok(saved) => saved,
        Err(error) => {
            if !banner.is_empty() {
                app.files.drop(&[banner]).await;
            }
            return Err(error);
        }
    };
    activity::tell(&app, Kind::CommunityEventInvite, me.id, id, added);
    // The event is saved. An error now would make the app send it again.
    Ok(match detail(&app, me.id, id).await {
        Ok(event) => (StatusCode::CREATED, Json(event)).into_response(),
        Err(_) => {
            (StatusCode::CREATED, Json(json!({ "message": "event created successfully", "id": id }))).into_response()
        }
    })
}
