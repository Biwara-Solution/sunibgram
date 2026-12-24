use super::{
    event::{access, event_not_found, only_admins},
    form::{check_invited, invite, read_fields},
    show_event::{Event, detail},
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
use axum::{Json, extract::State};

pub(super) async fn update(State(app): State<App>, me: Me, Path(id): Path<i64>, form: Form) -> Result<Json<Event>> {
    let fields = read_fields(&form)?;
    let community = access(&app, id, me.id).await?.community_id;
    only_admins(&app, community, me.id, "forbidden: only community admins can edit events").await?;
    let banner = form.file("banner");
    banner.map(check_image).transpose()?;
    let banner = match banner {
        Some(file) => Some(app.files.store(Place::CommunityEventBanner, file).await?),
        None => None,
    };
    let clear = form.text("clear_banner").eq_ignore_ascii_case("true");
    let saving = async {
        let mut change = app.write.begin().await?;
        let public = lock(&mut change, community).await?;
        require_admin(&mut change, community, me.id).await?;
        if let Some(invited) = &fields.invited {
            check_invited(&mut change, community, public, invited).await?;
        }
        let changed = sqlx::query!(
            "UPDATE community_events SET title = $2, description = $3, location = $4, start_time = $5,
                end_time = $6, banner_object_name = COALESCE($7, banner_object_name), updated_at = now()
            WHERE id = $1",
            id,
            fields.title,
            fields.description,
            fields.location,
            fields.start,
            fields.end,
            banner.as_deref().or(clear.then_some(""))
        )
        .execute(&mut *change)
        .await?;
        if changed.rows_affected() == 0 {
            return Err(event_not_found());
        }
        let mut added = Vec::new();
        if let Some(invited) = &fields.invited {
            // Nobody keeps a notice about an invitation that was taken back.
            sqlx::query!(
                "WITH gone AS (
                    DELETE FROM community_event_invitees WHERE community_event_id = $1 AND user_id <> ALL($2)
                    RETURNING user_id
                )
                DELETE FROM notifications n USING gone
                WHERE n.recipient_user_id = gone.user_id AND n.type = 'community_event_invite' AND n.reference_id = $1",
                id,
                invited
            )
            .execute(&mut *change)
            .await?;
            added = invite(&mut change, id, invited).await?;
        }
        change.commit().await?;
        Ok::<Vec<i64>, Error>(added)
    };
    let added = match saving.await {
        Ok(added) => added,
        Err(error) => {
            if let Some(banner) = banner {
                app.files.drop(&[banner]).await;
            }
            return Err(error);
        }
    };
    activity::tell(&app, Kind::CommunityEventInvite, me.id, id, added);
    Ok(Json(detail(&app, me.id, id).await?))
}
