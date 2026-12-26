//! The WebSocket needs a real port.

use std::time::Duration;

use axum::http::Method;
use futures_util::{SinkExt, StreamExt};
use serde_json::{Value, json};
use sqlx::PgPool;
use tokio::{net::TcpStream, time::timeout};
use tokio_tungstenite::{
    MaybeTlsStream, WebSocketStream, connect_async,
    tungstenite::{Error, Message, client::IntoClientRequest, http::header},
};

use crate::support::{ORIGIN, Person, Site};

type Socket = WebSocketStream<MaybeTlsStream<TcpStream>>;

const PROTOCOL: &str = "sunibgram.access.v1";

/// Serves the site on a port and returns the address of its WebSocket.
async fn serve(site: &Site) -> String {
    let live = site.app.live.clone();
    tokio::spawn(async move { live.listen().await });
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = format!("ws://{}/ws", listener.local_addr().unwrap());
    let router = sunibgram::app::serve::router(&site.app);
    tokio::spawn(async move { axum::serve(listener, router).await });
    address
}

/// The status of a refused connection.
async fn open(address: &str, token: Option<&str>, origin: Option<&str>) -> Result<Socket, u16> {
    let mut request = address.into_client_request().unwrap();
    if let Some(token) = token {
        let offered = format!("{PROTOCOL}, {token}").parse().unwrap();
        request.headers_mut().insert(header::SEC_WEBSOCKET_PROTOCOL, offered);
    }
    if let Some(origin) = origin {
        request.headers_mut().insert(header::ORIGIN, origin.parse().unwrap());
    }
    match connect_async(request).await {
        Ok((socket, _)) => Ok(socket),
        Err(Error::Http(answer)) => Err(answer.status().as_u16()),
        Err(error) => panic!("{error}"),
    }
}

async fn next(socket: &mut Socket) -> Option<Message> {
    let received = timeout(Duration::from_secs(10), socket.next()).await.expect("something arrives");
    received.and_then(Result::ok)
}

/// Connects and waits until the server listens to this connection.
async fn connected(address: &str, who: &Person) -> Socket {
    let mut socket = open(address, Some(&who.token), Some(ORIGIN)).await.unwrap();
    socket.send(Message::Ping(Default::default())).await.unwrap();
    while !matches!(next(&mut socket).await, Some(Message::Pong(_))) {}
    socket
}

/// The next live event.
async fn event(socket: &mut Socket) -> Value {
    loop {
        match next(socket).await.expect("the connection stays open") {
            Message::Text(text) => return serde_json::from_str(&text).unwrap(),
            _ => continue,
        }
    }
}

async fn closes(socket: &mut Socket) {
    while let Some(message) = next(socket).await {
        if message.is_close() {
            break;
        }
    }
}

async fn room(site: &Site, one: &Person, two: &Person) -> i64 {
    let answer = site.post("/api/chats/rooms/private", one, json!({ "target_user_id": two.id })).await.ok();
    answer["room_id"].as_i64().unwrap()
}

#[sqlx::test(migrations = "./migrations")]
async fn only_a_signed_in_person_of_our_site_connects(db: PgPool) {
    let site = Site::new(db).await;
    let who = site.student("who").await;
    let address = serve(&site).await;

    assert_eq!(open(&address, None, Some(ORIGIN)).await.err(), Some(401));
    assert_eq!(open(&address, Some("not-a-token"), Some(ORIGIN)).await.err(), Some(401));
    assert_eq!(open(&address, Some(&who.token), Some("https://evil.com")).await.err(), Some(403));
    assert_eq!(open(&address, Some(&who.token), Some("null")).await.err(), Some(403));
    // A program that is no browser says nothing about its site.
    assert!(open(&address, Some(&who.token), None).await.is_ok());
}

#[sqlx::test(migrations = "./migrations")]
async fn one_person_connects_thirty_times_a_minute(db: PgPool) {
    let site = Site::new(db).await;
    let (who, other) = (site.student("who").await, site.student("other").await);
    let address = serve(&site).await;

    for turn in 0..30 {
        assert!(open(&address, Some(&who.token), Some(ORIGIN)).await.is_ok(), "{turn}");
    }
    assert_eq!(open(&address, Some(&who.token), Some(ORIGIN)).await.err(), Some(429));
    assert!(open(&address, Some(&other.token), Some(ORIGIN)).await.is_ok());
}

#[sqlx::test(migrations = "./migrations")]
async fn a_connection_that_sends_too_much_is_closed(db: PgPool) {
    let site = Site::new(db).await;
    let who = site.student("who").await;
    let address = serve(&site).await;

    let mut large = connected(&address, &who).await;
    large.send(Message::text("a".repeat(4097))).await.unwrap();
    closes(&mut large).await;

    let mut many = connected(&address, &who).await;
    for _ in 0..41 {
        // The server can close before all are written.
        if many.send(Message::text("x")).await.is_err() {
            break;
        }
    }
    closes(&mut many).await;
}

#[sqlx::test(migrations = "./migrations")]
async fn typing_reaches_only_the_others_in_the_room(db: PgPool) {
    let site = Site::new(db).await;
    let (one, two, three) = (site.student("one").await, site.student("two").await, site.student("three").await);
    let shared = room(&site, &one, &two).await;
    let other = room(&site, &one, &three).await;
    let address = serve(&site).await;
    let mut first = connected(&address, &one).await;
    let mut second = connected(&address, &two).await;
    let mut third = connected(&address, &three).await;
    let typing = |room: i64| Message::text(json!({ "event": "typing:start", "room_id": room }).to_string());

    // Someone outside the room reaches nobody in it.
    third.send(typing(shared)).await.unwrap();
    third.send(typing(other)).await.unwrap();
    let heard = event(&mut first).await;
    assert_eq!(heard, json!({ "event": "typing:start", "data": { "room_id": other, "user_id": three.id } }));

    first.send(typing(shared)).await.unwrap();
    let heard = event(&mut second).await;
    assert_eq!(heard, json!({ "event": "typing:start", "data": { "room_id": shared, "user_id": one.id } }));

    // Neither the sender nor the third person heard it: the next they get is a message.
    for (room, from, to) in [(shared, &two, &mut first), (other, &one, &mut third)] {
        let path = format!("/api/chats/rooms/{room}/messages");
        site.form(Method::POST, &path, Some(from), &[("message", "hi")], &[]).await.ok();
        assert_eq!(event(to).await["event"], "message:new");
    }
}

#[sqlx::test(migrations = "./migrations")]
async fn the_end_of_a_session_closes_its_connection(db: PgPool) {
    let site = Site::new(db).await;
    let who = site.student("who").await;
    let address = serve(&site).await;
    let mut socket = connected(&address, &who).await;

    site.send(Method::POST, "/api/auth/logout", None, Some(&who.secret), None).await.ok();
    closes(&mut socket).await;
    assert_eq!(open(&address, Some(&who.token), Some(ORIGIN)).await.err(), Some(401));
}

#[sqlx::test(migrations = "./migrations")]
async fn every_change_of_a_message_reaches_the_others_at_once(db: PgPool) {
    let site = Site::new(db).await;
    let (one, two) = (site.student("one").await, site.student("two").await);
    let shared = room(&site, &one, &two).await;
    let address = serve(&site).await;
    let chat = super::say(&site, shared, &one, "helo").await;
    let mut other = connected(&address, &two).await;

    super::edit(&site, chat, &one, "hello").await.ok();
    let heard = event(&mut other).await;
    assert_eq!((&heard["event"], &heard["data"]["message"]), (&json!("message:edited"), &json!("hello")));
    super::react(&site, chat, &two, "👍").await.ok();
    let heard = event(&mut other).await;
    assert_eq!((&heard["event"], &heard["data"]["emoji"]), (&json!("message:reaction:added"), &json!("👍")));
    site.delete(&format!("/api/chats/messages/{chat}/reactions/%F0%9F%91%8D"), &two).await.ok();
    assert_eq!(event(&mut other).await["event"], "message:reaction:removed");
    super::read(&site, shared, &two, chat).await.ok();
    let heard = event(&mut other).await;
    assert_eq!((&heard["event"], &heard["data"]["read_by"]), (&json!("message:read"), &json!(two.id)));
    site.delete(&format!("/api/chats/messages/{chat}"), &one).await.ok();
    let heard = event(&mut other).await;
    assert_eq!((&heard["event"], &heard["data"]["chat_id"]), (&json!("message:deleted"), &json!(chat)));
    site.block(&one, &two).await;
    assert_eq!(event(&mut other).await["event"], "room:changed");
}

#[sqlx::test(migrations = "./migrations")]
async fn an_eleventh_open_app_closes_the_first(db: PgPool) {
    let site = Site::new(db).await;
    let who = site.student("who").await;
    let address = serve(&site).await;
    let mut open = Vec::new();
    for _ in 0..11 {
        open.push(connected(&address, &who).await);
    }
    assert_eq!(event(&mut open[0]).await["event"], "replaced");
    closes(&mut open[0]).await;
    open[1].send(Message::Ping(Default::default())).await.unwrap();
    assert!(matches!(next(&mut open[1]).await, Some(Message::Pong(_))));
}
