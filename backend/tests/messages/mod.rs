mod groups;
mod list_chats;
mod live;
mod open_private;
mod read_messages;
mod send_message;
mod share_post;
mod unsend_message;

use crate::support::{Answer, ORIGIN, Person, Site, ids, photo};
use axum::{body::Body, extract::Request, http::Method, http::header};
use futures_util::future::join_all;
use serde_json::{Value, json};
use sqlx::PgPool;

async fn private(site: &Site, who: &Person, other: &Person) -> i64 {
    let answer = site.post("/api/chats/rooms/private", who, json!({ "target_user_id": other.id })).await.ok();
    answer["room_id"].as_i64().unwrap()
}

async fn group(site: &Site, who: &Person, members: &[i64]) -> Answer {
    site.post("/api/chats/rooms/group", who, json!({ "name": "Study", "member_ids": members })).await
}

async fn made_group(site: &Site, who: &Person, members: &[&Person]) -> i64 {
    let members: Vec<i64> = members.iter().map(|member| member.id).collect();
    group(site, who, &members).await.ok()["room_id"].as_i64().unwrap()
}

async fn add(site: &Site, room: i64, who: &Person, members: &[i64]) -> Answer {
    site.post(&format!("/api/chats/rooms/{room}/members"), who, json!({ "user_ids": members })).await
}

async fn send_form(
    site: &Site,
    room: i64,
    who: &Person,
    fields: &[(&str, &str)],
    files: &[(&str, &str, &[u8])],
) -> Answer {
    site.form(Method::POST, &format!("/api/chats/rooms/{room}/messages"), Some(who), fields, files).await
}

async fn say(site: &Site, room: i64, who: &Person, message: &str) -> i64 {
    let answer = send_form(site, room, who, &[("message", message)], &[]).await.ok();
    answer["data"]["chat_id"].as_i64().unwrap()
}

async fn messages(site: &Site, room: i64, who: &Person) -> Value {
    site.get(&format!("/api/chats/rooms/{room}/messages"), who).await.ok()
}

async fn read(site: &Site, room: i64, who: &Person, chat: i64) -> Answer {
    site.post("/api/chats/messages/read", who, json!({ "room_id": room, "chat_id": chat })).await
}

async fn react(site: &Site, chat: i64, who: &Person, emoji: &str) -> Answer {
    site.post(&format!("/api/chats/messages/{chat}/reactions"), who, json!({ "emoji": emoji })).await
}

async fn edit(site: &Site, chat: i64, who: &Person, message: &str) -> Answer {
    site.patch(&format!("/api/chats/messages/{chat}"), who, json!({ "message": message })).await
}

async fn unread(site: &Site, who: &Person) -> (Vec<i64>, Vec<i64>) {
    let answer = site.get("/api/chats/unread", who).await.ok();
    let numbers = |name: &str| {
        let mut rooms: Vec<i64> = answer[name].as_array().unwrap().iter().filter_map(Value::as_i64).collect();
        rooms.sort();
        rooms
    };
    (numbers("unread"), numbers("muted"))
}

async fn members_are_counted(site: &Site, room: i64) -> i64 {
    let rows = site.number(&format!("SELECT count(*) FROM chat_room_members WHERE room_id = {room}")).await;
    let counted = site.number(&format!("SELECT member_count::bigint FROM chat_rooms WHERE room_id = {room}")).await;
    assert_eq!(counted, rows);
    rows
}
