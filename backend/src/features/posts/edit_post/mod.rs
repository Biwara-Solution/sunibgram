use super::{
    content::{check_content, check_media, check_media_count, read_gifs, save_hashtags, save_media},
    create_post::may_write_in,
    poll::POLL_FIELDS,
    post::{find_own, forget},
};
use crate::{
    app::App,
    platform::{
        error::{Error, Result, invalid, not_found},
        files::Place,
        http::{Form, Me, Path},
    },
};
use axum::{Json, extract::State};
use serde_json::{Value, json};
use std::collections::BTreeSet;

/// The photos that stay, sent as several fields or as one with commas. None when the app says nothing.
fn read_kept(form: &Form) -> Result<Option<BTreeSet<i64>>> {
    if form.sent("keep_media_ids").is_none() {
        return Ok(None);
    }
    let ids = form.texts("keep_media_ids").iter().flat_map(|ids| ids.split(',')).map(str::trim);
    let ids = ids.filter(|id| !id.is_empty()).map(str::parse).collect::<std::result::Result<_, _>>();
    ids.map(Some).map_err(|_| invalid("bad_request", "invalid keep_media_ids"))
}

pub(super) async fn edit(State(app): State<App>, me: Me, Path(id): Path<i64>, form: Form) -> Result<Json<Value>> {
    if POLL_FIELDS.iter().any(|field| form.sent(field).is_some()) || form.file("poll_option_images").is_some() {
        return Err(invalid("poll_fixed", "poll cannot be edited"));
    }
    let content = form.text("content").trim();
    check_content(content)?;
    let own = find_own(&app, me.id, id).await?;
    if own.is_repost() {
        return Err(invalid("bad_request", "cannot edit a repost"));
    }
    if let Some(community) = own.community_id {
        may_write_in(&app.read, me.id, community).await?;
    }
    let files = form.files("files");
    files.iter().try_for_each(check_media)?;
    let gifs = read_gifs(&form)?;
    let had: BTreeSet<i64> = own.media.iter().map(|media| media.id).collect();
    let keep = match read_kept(&form)? {
        Some(keep) => keep,
        None if files.is_empty() && gifs.is_empty() => had.clone(),
        None => BTreeSet::new(),
    };
    check_media_count(keep.len() + files.len() + gifs.len())?;
    if !keep.is_subset(&had) {
        return Err(not_found("media_not_found", "media not found"));
    }
    if content.is_empty() && keep.is_empty() && files.is_empty() && gifs.is_empty() && own.poll.is_none() {
        return Err(invalid("post_empty", "post is empty"));
    }
    let stored = app.files.store_all(Place::Post, &files).await?;
    let keep: Vec<i64> = keep.into_iter().collect();
    let saving = async {
        let mut change = app.write.begin().await?;
        sqlx::query!("UPDATE threads SET content = $2, updated_at = now() WHERE thread_id = $1", id, content)
            .execute(&mut *change)
            .await?;
        sqlx::query!("DELETE FROM thread_media WHERE thread_id = $1 AND media_id <> ALL($2)", id, &keep)
            .execute(&mut *change)
            .await?;
        save_media(&mut change, id, &files, &stored, &gifs).await?;
        sqlx::query!("DELETE FROM thread_hashtags WHERE thread_id = $1", id).execute(&mut *change).await?;
        save_hashtags(&mut change, id, content).await?;
        change.commit().await?;
        Ok::<(), Error>(())
    };
    if let Err(error) = saving.await {
        app.files.drop(&stored).await;
        return Err(error);
    }
    forget(&app, &[id]).await;
    Ok(Json(json!({ "message": "thread updated successfully" })))
}
