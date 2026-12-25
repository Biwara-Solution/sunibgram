use super::{
    crypto,
    message::{check_text, sent},
    open_private, room,
};
use crate::{
    app::App,
    features::{
        people,
        posts::{self, post::add_to, visible::find_visible},
    },
    platform::{
        error::{Result, invalid},
        http::{Json as Body, Me, Path},
    },
};
use axum::{Json, extract::State, http::StatusCode};
use serde::Deserialize;
use serde_json::{Value, json};

const PEOPLE_MOST: usize = 20;

#[derive(Deserialize)]
pub(super) struct Share {
    #[serde(default)]
    user_ids: Vec<i64>,
    message: Option<String>,
}

/// The people to share with, each once.
fn recipients(me: i64, ids: &[i64]) -> Result<Vec<i64>> {
    if ids.is_empty() {
        return Err(invalid("user_ids_required", "user_ids required"));
    }
    if ids.len() > PEOPLE_MOST {
        return Err(invalid("too_many_people", format!("cannot share with more than {PEOPLE_MOST} users at once")));
    }
    let mut people: Vec<i64> = ids.iter().copied().filter(|&id| id != me).collect();
    people.sort_unstable();
    people.dedup();
    if people.is_empty() {
        return Err(invalid("no_recipients", "no valid recipients"));
    }
    Ok(people)
}

pub(super) async fn share(
    State(app): State<App>,
    me: Me,
    Path(id): Path<i64>,
    Body(share): Body<Share>,
) -> Result<(StatusCode, Json<Value>)> {
    let asked = recipients(me.id, &share.user_ids)?;
    let post = find_visible(&app, me.id, id).await?;
    let message = check_text(share.message.as_deref().unwrap_or_default())?;

    let blocked = people::blocked_among(&app, me.id, &asked).await?;
    let mut people = room::existing(&app, &asked).await?;
    people.retain(|id| !blocked.contains(id));
    if people.is_empty() {
        return Err(invalid("share_failed", "failed to deliver share"));
    }

    let mut change = app.write.begin().await?;
    let opened = open_private::open_private(&app, &mut change, me.id, &people).await?;
    let room_ids: Vec<i64> = opened.iter().map(|room| room.room).collect();
    let messages = opened
        .iter()
        .map(|room| if message.is_empty() { Ok(None) } else { crypto::seal(&room.key, message.as_bytes()).map(Some) })
        .collect::<Result<Vec<_>>>()?;
    // A message to the author about their 24-hour post is a comment on it.
    let answer = post.is_day_post() && asked == [post.user_id];
    add_to(&mut change, if answer { "comment_count" } else { "share_count" }, post.id, 1).await?;
    let made = sqlx::query!(
        "INSERT INTO chats (room_id, sender_id, message, shared_thread_id)
        SELECT new.room, $3, new.message, $4 FROM unnest($1::bigint[], $2::text[]) AS new (room, message)
        RETURNING room_id, chat_id",
        &room_ids,
        &messages as &[Option<String>],
        me.id,
        post.id
    )
    .fetch_all(&mut *change)
    .await?;
    let (in_rooms, chats): (Vec<i64>, Vec<i64>) = made.iter().map(|chat| (chat.room_id, chat.chat_id)).unzip();
    sent(&mut change, me.id, &in_rooms, &chats).await?;
    change.commit().await?;
    posts::forget(&app, &[post.id]).await;

    // The app loads the message itself, so a post that the other may not see stays hidden.
    for room in &opened {
        app.live.send(&[me.id, room.other], "room:changed", json!({ "room_id": room.room })).await;
    }
    let answer = json!({ "message": "shared via chat successfully", "recipient_count": opened.len() });
    Ok((StatusCode::CREATED, Json(answer)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_share_reaches_at_most_twenty_others() {
        assert_eq!(recipients(1, &[3, 2, 3, 1]).unwrap(), [2, 3]);
        assert_eq!(recipients(1, &[]).unwrap_err().code, "user_ids_required");
        assert_eq!(recipients(1, &[1, 1]).unwrap_err().code, "no_recipients");
        assert_eq!(recipients(1, &(2..23).collect::<Vec<_>>()).unwrap_err().code, "too_many_people");
    }
}
