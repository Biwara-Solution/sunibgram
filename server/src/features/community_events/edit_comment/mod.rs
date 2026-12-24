use super::comment::{Comment, Words, comment_not_found, find, must_see, read_content, row};
use crate::{
    app::App,
    platform::{
        error::{Result, forbidden},
        http::{Json as Body, Me, Path},
    },
};
use axum::{Json, extract::State};

pub(super) async fn edit(
    State(app): State<App>,
    me: Me,
    Path((event, comment)): Path<(i64, i64)>,
    Body(words): Body<Words>,
) -> Result<Json<Comment>> {
    let content = read_content(&words.content)?;
    let found = row(&app, event, comment).await?.ok_or_else(comment_not_found)?;
    if found.user_id != me.id {
        return Err(forbidden("not_yours", "forbidden: you cannot edit this comment"));
    }
    must_see(&app, event, me.id, "forbidden: you cannot view this event").await?;
    sqlx::query!(
        "UPDATE community_event_comments SET content = $2, updated_at = now() WHERE id = $1",
        comment,
        content
    )
    .execute(&app.write)
    .await?;
    Ok(Json(find(&app, event, comment).await?.ok_or_else(comment_not_found)?))
}
