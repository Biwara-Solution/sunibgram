use super::{
    crypto,
    room::{room_not_found, target_not_found},
};
use crate::{
    app::App,
    features::people,
    platform::{
        error::{Result, invalid},
        http::{Json as Body, Me},
    },
};
use axum::{Json, extract::State, http::StatusCode};
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::PgConnection;
use std::collections::{HashMap, HashSet};

/// The room of `me` and one other person.
pub struct Opened {
    pub other: i64,
    pub room: i64,
    pub key: [u8; 32],
}

/// Finds or makes the private rooms of `me` with `others`, who are all different and not `me`. The unique
/// pair key gives two people one room, also when both open it at once. The rooms stay locked.
pub async fn open_private(app: &App, change: &mut PgConnection, me: i64, others: &[i64]) -> Result<Vec<Opened>> {
    let mut pairs: Vec<(String, i64)> =
        others.iter().map(|&other| (format!("{}:{}", me.min(other), me.max(other)), other)).collect();
    // Always made in the same order, so two people who share with the same friends do not wait for each other.
    pairs.sort();
    let names: Vec<String> = pairs.iter().map(|pair| pair.0.clone()).collect();
    let there: HashSet<String> =
        sqlx::query_scalar!(r#"SELECT pair_key AS "pair!" FROM chat_rooms WHERE pair_key = ANY($1)"#, &names)
            .fetch_all(&mut *change)
            .await?
            .into_iter()
            .collect();
    let (missing, keys): (Vec<String>, Vec<String>) = names
        .iter()
        .filter(|name| !there.contains(*name))
        .map(|name| Ok((name.clone(), crypto::new_key(&app.config.chat_master_key)?.1)))
        .collect::<Result<Vec<_>>>()?
        .into_iter()
        .unzip();
    if !missing.is_empty() {
        let made = sqlx::query!(
            r#"INSERT INTO chat_rooms (type, pair_key, encrypted_key, member_count)
            SELECT 'private', new.pair, new.key, 2 FROM unnest($1::text[], $2::text[]) AS new (pair, key)
            ON CONFLICT (pair_key) DO NOTHING
            RETURNING room_id, pair_key AS "pair!""#,
            &missing,
            &keys
        )
        .fetch_all(&mut *change)
        .await?;
        let other_of: HashMap<&str, i64> = pairs.iter().map(|(pair, other)| (pair.as_str(), *other)).collect();
        let (rooms, people): (Vec<i64>, Vec<i64>) =
            made.iter().flat_map(|room| [(room.room_id, me), (room.room_id, other_of[room.pair.as_str()])]).unzip();
        sqlx::query!(
            "INSERT INTO chat_room_members (room_id, user_id) SELECT * FROM unnest($1::bigint[], $2::bigint[])",
            &rooms,
            &people
        )
        .execute(&mut *change)
        .await?;
    }
    let rooms = sqlx::query!(
        r#"SELECT room_id, pair_key AS "pair!", encrypted_key FROM chat_rooms WHERE pair_key = ANY($1)
        ORDER BY room_id FOR NO KEY UPDATE"#,
        &names
    )
    .fetch_all(&mut *change)
    .await?;
    let other_of: HashMap<&str, i64> = pairs.iter().map(|(pair, other)| (pair.as_str(), *other)).collect();
    rooms
        .into_iter()
        .map(|room| {
            Ok(Opened {
                other: other_of[room.pair.as_str()],
                room: room.room_id,
                key: crypto::room_key(&app.config.chat_master_key, &room.encrypted_key)?,
            })
        })
        .collect()
}

#[derive(Deserialize)]
pub(super) struct NewPrivate {
    #[serde(default)]
    target_user_id: i64,
}

pub(super) async fn create_private(
    State(app): State<App>,
    me: Me,
    Body(new): Body<NewPrivate>,
) -> Result<(StatusCode, Json<Value>)> {
    let other = new.target_user_id;
    if other == me.id {
        return Err(invalid("chat_self", "cannot create private room with yourself"));
    }
    let tie = people::tie(&app, me.id, other)
        .await
        .map_err(|error| if error.is("user_not_found") { target_not_found() } else { error })?;
    if tie.blocked {
        return Err(people::is_blocked());
    }
    let mut change = app.write.begin().await?;
    let room = open_private(&app, &mut change, me.id, &[other]).await?.first().ok_or_else(room_not_found)?.room;
    change.commit().await?;
    Ok((StatusCode::CREATED, Json(json!({ "room_id": room }))))
}
