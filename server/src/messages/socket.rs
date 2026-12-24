//! The WebSocket at /ws, outside /api. It carries the live events to the app, and the app sends only that
//! someone is typing.

use std::time::Duration;

use axum::{
    Router,
    extract::{
        State,
        ws::{Message, WebSocket, WebSocketUpgrade},
    },
    http::{HeaderMap, header},
    response::Response,
    routing::get,
};
use serde::Deserialize;
use serde_json::json;
use tokio::time::{Instant, interval_at, sleep_until, timeout};

use super::{members, seat};
use crate::{
    app::App,
    core::{
        error::{Result, forbidden},
        http::{Me, bearer, who},
        limits::Limit,
        session,
    },
};

/// The browser lets a page add nothing but subprotocols to the handshake, so the app sends this name and
/// then its token.
const PROTOCOL: &str = "sunibgram.access.v1";
const CONNECTS: Limit = Limit::new("ws_connect", 30, 60);
const PING_EVERY: Duration = Duration::from_secs(25);
/// A connection that stays silent this long is gone.
const ANSWER_WITHIN: Duration = Duration::from_secs(60);
const WRITE_WITHIN: Duration = Duration::from_secs(10);
const MOST_SIZE: usize = 4096;
/// Typing is the only thing the app sends, twice per burst.
const MOST_EVENTS: u32 = 40;
const EVENTS_PER: Duration = Duration::from_secs(10);

pub fn routes() -> Router<App> {
    Router::new().route("/ws", get(connect))
}

fn token(headers: &HeaderMap) -> Option<&str> {
    bearer(headers).or_else(|| {
        let offered = headers.get(header::SEC_WEBSOCKET_PROTOCOL)?.to_str().ok()?;
        let mut offered = offered.split(',').map(str::trim);
        offered.find(|name| *name == PROTOCOL)?;
        offered.find(|token| !token.is_empty())
    })
}

/// A browser always says which site opens the connection. Other programs say nothing.
fn allowed(origin: Option<&str>, sites: &[String]) -> bool {
    origin.is_none_or(|origin| sites.iter().any(|site| site == origin))
}

async fn connect(State(app): State<App>, headers: HeaderMap, upgrade: WebSocketUpgrade) -> Result<Response> {
    let origin = headers.get(header::ORIGIN).map(|origin| origin.to_str().unwrap_or_default());
    if !allowed(origin, &app.config.allowed_origins) {
        return Err(forbidden("origin_not_allowed", "origin not allowed"));
    }
    let me = who(&app, token(&headers)).await?;
    CONNECTS.allow(&app.cache, me.id).await?;
    Ok(upgrade
        .protocols([PROTOCOL])
        .max_message_size(MOST_SIZE)
        .max_frame_size(MOST_SIZE)
        .on_upgrade(async move |socket| talk(app, me, socket).await))
}

/// Counts what one connection sends.
struct Events {
    since: Instant,
    count: u32,
}

impl Events {
    /// False when there were too many.
    fn add(&mut self, now: Instant) -> bool {
        if now - self.since > EVENTS_PER {
            *self = Self { since: now, count: 0 };
        }
        self.count += 1;
        self.count <= MOST_EVENTS
    }
}

async fn talk(app: App, me: Me, mut socket: WebSocket) {
    let (id, mut messages) = app.live.connect(me.id, &me.claims.sid);
    let mut ping = interval_at(Instant::now() + PING_EVERY, PING_EVERY);
    let mut heard = Instant::now();
    let mut events = Events { since: heard, count: 0 };
    loop {
        let send = tokio::select! {
            received = socket.recv() => {
                let Some(Ok(received)) = received else { break };
                heard = Instant::now();
                match received {
                    Message::Text(text) => {
                        if !events.add(heard) {
                            break;
                        }
                        typing(&app, me.id, &text).await;
                    }
                    Message::Binary(_) if !events.add(heard) => break,
                    _ => {}
                }
                continue;
            }
            message = messages.recv() => match message {
                Some(message) => Message::Text(message),
                // The session ended, the server stops, or this connection fell too far behind.
                None => {
                    let _ = timeout(WRITE_WITHIN, socket.send(Message::Close(None))).await;
                    break;
                }
            },
            _ = ping.tick() => {
                // The word to close it can get lost on the way from another server.
                let ended = session::find(&app, &me.claims.sid).await;
                if ended.is_ok_and(|user| user != Some(me.id)) {
                    break;
                }
                Message::Ping(Default::default())
            }
            () = sleep_until(heard + ANSWER_WITHIN) => break,
        };
        if !timeout(WRITE_WITHIN, socket.send(send)).await.is_ok_and(|sent| sent.is_ok()) {
            break;
        }
    }
    app.live.disconnect(me.id, id);
}

#[derive(Deserialize)]
struct Typing {
    event: String,
    room_id: i64,
}

fn read_typing(text: &str) -> Option<Typing> {
    let typing: Typing = serde_json::from_str(text).ok()?;
    matches!(typing.event.as_str(), "typing:start" | "typing:stop").then_some(typing)
}

/// Passes it on to the others in the room. A failure is in the log, and lost typing does not matter.
async fn typing(app: &App, me: i64, text: &str) {
    let Some(Typing { event, room_id }) = read_typing(text) else { return };
    let Ok(seat) = seat(app, me, room_id).await else { return };
    if seat.may_write().is_err() {
        return;
    }
    let Ok(mut others) = members(app, room_id).await else { return };
    others.retain(|&other| other != me);
    app.live.send(&others, &event, json!({ "room_id": room_id, "user_id": me })).await;
}

#[cfg(test)]
mod tests {
    use axum::http::HeaderValue;

    use super::*;

    #[test]
    fn the_token_comes_after_the_name_of_the_protocol() {
        let offered = |value| {
            let mut headers = HeaderMap::new();
            headers.insert(header::SEC_WEBSOCKET_PROTOCOL, HeaderValue::from_static(value));
            token(&headers).map(str::to_owned)
        };
        assert_eq!(offered("sunibgram.access.v1, abc.def").as_deref(), Some("abc.def"));
        assert_eq!(offered("abc.def"), None);
        assert_eq!(offered("sunibgram.access.v1"), None);
    }

    #[test]
    fn only_our_site_connects_from_a_browser() {
        let sites = ["https://sunibgram.id".to_owned()];
        assert!(allowed(Some("https://sunibgram.id"), &sites));
        assert!(allowed(None, &sites));
        assert!(!allowed(Some("https://evil.com"), &sites));
        assert!(!allowed(Some("null"), &sites));
    }

    #[test]
    fn a_flood_is_cut_off() {
        let start = Instant::now();
        let mut events = Events { since: start, count: 0 };
        assert!((0..MOST_EVENTS).all(|_| events.add(start)));
        assert!(!events.add(start));
        assert!(events.add(start + EVENTS_PER + Duration::from_secs(1)));
    }

    #[test]
    fn only_typing_is_read() {
        assert_eq!(read_typing(r#"{"event":"typing:start","room_id":3}"#).unwrap().room_id, 3);
        assert!(read_typing(r#"{"event":"message:new","room_id":3}"#).is_none());
        assert!(read_typing("hello").is_none());
    }
}
