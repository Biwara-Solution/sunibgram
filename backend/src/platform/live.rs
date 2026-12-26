//! Events for open apps. Every event also goes through Redis to the other servers. When Redis is
//! down, people on the same server still get it.

use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};

use axum::extract::ws::Utf8Bytes;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tokio::sync::mpsc::{Receiver, Sender, channel};
use uuid::Uuid;

use super::cache::Cache;

const CHANNEL: &str = "live";
/// How far a slow connection may fall behind before it is closed. The app then connects again and
/// loads what it missed, so one bad phone never holds up the others.
const MOST_WAITING: usize = 64;

/// Open apps of one person on one server. One more closes the oldest.
const MOST_OF_ONE: usize = 10;

#[derive(Clone)]
pub struct Live {
    server: Uuid,
    cache: Cache,
    people: Arc<Mutex<People>>,
}

#[derive(Default)]
struct People {
    connections: HashMap<i64, Vec<Connection>>,
    closed: bool,
}

struct Connection {
    id: Uuid,
    session: String,
    messages: Sender<Utf8Bytes>,
}

/// What servers send each other.
#[derive(Default, Serialize, Deserialize)]
struct Signal {
    from: Uuid,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    users: Vec<i64>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    message: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    end_sessions: Vec<String>,
}

impl Live {
    pub fn new(cache: Cache) -> Self {
        Self { server: Uuid::new_v4(), cache, people: Arc::default() }
    }

    /// Passes on what other servers send, for ever.
    pub async fn listen(&self) {
        self.cache
            .listen(CHANNEL, |message| {
                if let Ok(signal) = serde_json::from_slice::<Signal>(message)
                    && signal.from != self.server
                {
                    self.apply(&signal);
                }
            })
            .await;
    }

    /// The messages for one open app. They end when the connection must close.
    pub fn connect(&self, user: i64, session: &str) -> (Uuid, Receiver<Utf8Bytes>) {
        let (messages, receiver) = channel(MOST_WAITING);
        let id = Uuid::new_v4();
        let mut people = self.people.lock().unwrap();
        if !people.closed {
            let connections = people.connections.entry(user).or_default();
            if connections.len() >= MOST_OF_ONE {
                // Without this word it would come back at once and close the next one, for ever.
                let _ = connections.remove(0).messages.try_send(Utf8Bytes::from_static(r#"{"event":"replaced"}"#));
            }
            connections.push(Connection { id, session: session.into(), messages });
        }
        (id, receiver)
    }

    pub fn disconnect(&self, user: i64, id: Uuid) {
        let mut people = self.people.lock().unwrap();
        if let Some(connections) = people.connections.get_mut(&user) {
            connections.retain(|connection| connection.id != id);
            if connections.is_empty() {
                people.connections.remove(&user);
            }
        }
    }

    pub async fn send(&self, users: &[i64], event: &str, data: impl Into<Value>) {
        if !users.is_empty() {
            let message = json!({ "event": event, "data": data.into() }).to_string();
            self.everywhere(Signal { users: users.to_vec(), message, ..Signal::default() }).await;
        }
    }

    /// Closes the connections of sessions that ended.
    pub async fn end_sessions(&self, sessions: Vec<String>) {
        if !sessions.is_empty() {
            self.everywhere(Signal { end_sessions: sessions, ..Signal::default() }).await;
        }
    }

    pub fn close_all(&self) {
        let mut people = self.people.lock().unwrap();
        people.closed = true;
        people.connections.clear();
    }

    async fn everywhere(&self, mut signal: Signal) {
        signal.from = self.server;
        self.apply(&signal);
        if let Err(error) = self.cache.publish(CHANNEL, &signal).await {
            tracing::warn!("a live event did not reach the other servers: {error}");
        }
    }

    fn apply(&self, signal: &Signal) {
        let mut people = self.people.lock().unwrap();
        let message = Utf8Bytes::from(signal.message.as_str());
        for user in &signal.users {
            if let Some(connections) = people.connections.get_mut(user) {
                connections.retain(|connection| connection.messages.try_send(message.clone()).is_ok());
                if connections.is_empty() {
                    people.connections.remove(user);
                }
            }
        }
        if !signal.end_sessions.is_empty() {
            for connections in people.connections.values_mut() {
                connections.retain(|connection| !signal.end_sessions.contains(&connection.session));
            }
            people.connections.retain(|_, connections| !connections.is_empty());
        }
    }
}
