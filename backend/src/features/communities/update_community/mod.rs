use super::{
    community::{PUBLIC, lock, require_admin},
    form::{
        RULES_MOST, add_rules, check_name_and_category, read_fields, read_kept, read_rules, saving_failed,
        too_many_rules,
    },
};
use crate::{
    app::App,
    features::posts,
    platform::{
        error::{Error, Result, invalid},
        files::{Place, check_image},
        http::{Form, Me, Path},
    },
};
use axum::{Json, extract::State};
use serde_json::{Value, json};

pub(super) async fn update(State(app): State<App>, me: Me, Path(id): Path<i64>, form: Form) -> Result<Json<Value>> {
    require_admin(&mut *app.write.acquire().await?, id, me.id).await?;
    let fields = read_fields(&form)?;
    let kept = read_kept(form.texts("keep_rule_ids"))?;
    let rules = read_rules(form.texts("new_rules"))?;
    if kept.len() + rules.len() > RULES_MOST {
        return Err(too_many_rules());
    }
    let clear = form.text("clear_banner") == "true";
    let banner = form.file("banner");
    if clear && banner.is_some() {
        return Err(invalid("bad_request", "cannot upload banner and clear_banner simultaneously"));
    }
    banner.map(check_image).transpose()?;
    check_name_and_category(&app, &fields, Some(id)).await?;
    let banner = match banner {
        Some(file) => Some(app.files.store(Place::CommunityBanner, file).await?),
        None => None,
    };
    let confirmed = form.text("confirm_public") == "true";
    let saving = async {
        let mut change = app.write.begin().await?;
        let public = lock(&mut change, id).await?;
        require_admin(&mut change, id, me.id).await?;
        if !public && fields.visibility == PUBLIC && !confirmed {
            return Err(invalid("confirm_public", "confirm that everybody can read the old posts too"));
        }
        sqlx::query!(
            "UPDATE communities SET name = $2, description = $3, category_id = $4, visibility = $5,
                banner_object_name = COALESCE($6, banner_object_name), updated_at = now()
            WHERE community_id = $1",
            id,
            fields.name,
            fields.description,
            fields.category,
            fields.visibility,
            banner.as_deref().or(clear.then_some(""))
        )
        .execute(&mut *change)
        .await
        .map_err(saving_failed)?;
        sqlx::query!("DELETE FROM community_rules WHERE community_id = $1 AND id <> ALL($2)", id, &kept)
            .execute(&mut *change)
            .await?;
        // One statement, because the numbers are only checked when it ends.
        let ordered = sqlx::query!(
            "UPDATE community_rules r SET order_num = kept.place, updated_at = now()
            FROM unnest($2::bigint[]) WITH ORDINALITY AS kept (id, place)
            WHERE r.id = kept.id AND r.community_id = $1",
            id,
            &kept
        )
        .execute(&mut *change)
        .await?;
        if ordered.rows_affected() != kept.len() as u64 {
            return Err(invalid("bad_rules", "one or more keep_rule_ids do not belong to community"));
        }
        add_rules(&mut change, id, kept.len(), &rules).await?;
        change.commit().await?;
        Ok::<(), Error>(())
    };
    if let Err(error) = saving.await {
        if let Some(banner) = banner {
            app.files.drop(&[banner]).await;
        }
        return Err(error);
    }
    // The change is saved, so a failure here is only in the log.
    posts::forget(&app, &posts::newest_in_community(&app, id).await.unwrap_or_default()).await;
    Ok(Json(json!({ "message": "community updated successfully" })))
}
