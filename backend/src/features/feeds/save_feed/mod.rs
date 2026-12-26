use super::feed::{MOST, Sent, own};
use crate::{
    app::App,
    features::people,
    platform::{
        error::{Error, Result, invalid, refused_by},
        http::{Json as Body, Me, Path},
    },
};
use axum::{Json, extract::State};
use serde_json::{Value, json};
use sqlx::PgConnection;

/// Locks the person, so two requests at once cannot both take the last place.
pub(super) async fn check_room(change: &mut PgConnection, me: i64) -> Result<()> {
    sqlx::query!("SELECT user_id FROM users WHERE user_id = $1 FOR NO KEY UPDATE", me)
        .fetch_optional(&mut *change)
        .await?;
    let feeds = sqlx::query_scalar!(
        r#"SELECT (SELECT count(*) FROM feeds WHERE user_id = $1)
            + (SELECT count(*) FROM feed_followers a
                JOIN feeds f ON f.feed_id = a.feed_id AND f.is_public AND f.user_id <> $1
                WHERE a.user_id = $1) AS "feeds!""#,
        me
    )
    .fetch_one(change)
    .await?;
    if feeds >= MOST {
        return Err(invalid("feed_limit", "feed limit reached"));
    }
    Ok(())
}

fn name_refused(error: sqlx::Error) -> Error {
    match refused_by(&error) {
        Some("uq_feeds_user_name") => invalid("feed_name_taken", "feed name already exists"),
        _ => error.into(),
    }
}

/// Makes a feed, or changes the one with this id.
async fn save(app: &App, me: i64, id: Option<i64>, sent: Sent) -> Result<Json<Value>> {
    let sent = sent.clean()?;
    if let Some(id) = id {
        own(app, me, id).await?;
    }
    let blocked = people::blocked_among(app, me, &sent.people).await?;
    let mut change = app.write.begin().await?;
    let id = match id {
        None => {
            check_room(&mut change, me).await?;
            sqlx::query_scalar!(
                "INSERT INTO feeds (user_id, name, topics, is_public) VALUES ($1, $2, $3, $4) RETURNING feed_id",
                me,
                sent.name,
                &sent.topics,
                sent.is_public
            )
            .fetch_one(&mut *change)
            .await
            .map_err(name_refused)?
        }
        Some(id) => {
            sqlx::query!(
                "UPDATE feeds SET name = $3, topics = $4, is_public = $5 WHERE feed_id = $1 AND user_id = $2",
                id,
                me,
                sent.name,
                &sent.topics,
                sent.is_public
            )
            .execute(&mut *change)
            .await
            .map_err(name_refused)?;
            sqlx::query!("DELETE FROM feed_people WHERE feed_id = $1", id).execute(&mut *change).await?;
            id
        }
    };
    sqlx::query!(
        "INSERT INTO feed_people (feed_id, user_id)
        SELECT $1, user_id FROM users WHERE user_id = ANY($2) AND user_id <> ALL($3) AND delete_after IS NULL",
        id,
        &sent.people,
        &blocked
    )
    .execute(&mut *change)
    .await?;
    change.commit().await?;
    Ok(Json(json!({ "id": id })))
}

pub(super) async fn create(State(app): State<App>, me: Me, Body(sent): Body<Sent>) -> Result<Json<Value>> {
    save(&app, me.id, None, sent).await
}

pub(super) async fn change(
    State(app): State<App>,
    me: Me,
    Path(id): Path<i64>,
    Body(sent): Body<Sent>,
) -> Result<Json<Value>> {
    save(&app, me.id, Some(id), sent).await
}
