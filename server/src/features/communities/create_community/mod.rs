use super::{
    community::changed_for,
    form::{add_rules, check_name_and_category, read_fields, read_rules, saving_failed},
};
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

pub(super) async fn create(State(app): State<App>, me: Me, form: Form) -> Result<(StatusCode, Json<Value>)> {
    let fields = read_fields(&form)?;
    let rules = read_rules(form.texts("rules"))?;
    let banner = form.file("banner");
    banner.map(check_image).transpose()?;
    check_name_and_category(&app, &fields, None).await?;
    let banner = match banner {
        Some(file) => app.files.store(Place::CommunityBanner, file).await?,
        None => String::new(),
    };
    let saving = async {
        let mut change = app.write.begin().await?;
        let id = sqlx::query_scalar!(
            "INSERT INTO communities (user_id, name, description, category_id, visibility, banner_object_name)
            VALUES ($1, $2, $3, $4, $5, $6) RETURNING community_id",
            me.id,
            fields.name,
            fields.description,
            fields.category,
            fields.visibility,
            banner
        )
        .fetch_one(&mut *change)
        .await
        .map_err(saving_failed)?;
        sqlx::query!(
            "INSERT INTO community_members (community_id, user_id, role, admin_since) VALUES ($1, $2, 'ADMIN', now())",
            id,
            me.id
        )
        .execute(&mut *change)
        .await?;
        add_rules(&mut change, id, 0, &rules).await?;
        change.commit().await?;
        Ok::<i64, Error>(id)
    };
    let id = match saving.await {
        Ok(id) => id,
        Err(error) => {
            if !banner.is_empty() {
                app.files.drop(&[banner]).await;
            }
            return Err(error);
        }
    };
    changed_for(&app, me.id).await;
    Ok((StatusCode::CREATED, Json(json!({ "message": "community created successfully", "community_id": id }))))
}
