//! What is not a copy but a queue: emails that wait, and messages between the servers.

use super::{Answer, Cache, encode};
use futures_util::StreamExt;
use redis::{
    AsyncCommands,
    aio::{ConnectionManager, ConnectionManagerConfig},
    pipe,
};
use serde::Serialize;
use std::time::Duration;

impl Cache {
    pub async fn push(&self, list: &str, value: &impl Serialize) -> Answer<()> {
        let text = encode(value)?;
        self.ask(async |mut redis| redis.rpush(list, text).await).await
    }

    /// How many wait in these lists together.
    pub async fn waiting(&self, lists: &[&str]) -> Answer<i64> {
        let mut commands = pipe();
        for list in lists {
            commands.llen(*list);
        }
        Ok(self.run::<Vec<i64>>(commands).await?.iter().sum())
    }

    /// Puts what is in one list now at the end of another.
    pub async fn move_all(&self, from: &str, to: &str) -> Answer<()> {
        for _ in 0..self.waiting(&[from]).await? {
            let mut command = pipe();
            command.cmd("LMOVE").arg(from).arg(to).arg("LEFT").arg("RIGHT").ignore();
            self.run::<()>(command).await?;
        }
        Ok(())
    }

    /// A connection of its own, for a command that waits, such as BLPOP.
    pub async fn own_connection(&self) -> Answer<ConnectionManager> {
        let settings = ConnectionManagerConfig::new()
            .set_connection_timeout(Some(Duration::from_secs(1)))
            .set_response_timeout(None);
        ConnectionManager::new_with_config(self.client.clone(), settings).await
    }

    pub async fn publish(&self, channel: &str, value: &impl Serialize) -> Answer<()> {
        let text = encode(value)?;
        self.ask(async |mut redis| redis.publish(channel, text).await).await
    }

    /// Calls `handle` for each message, for ever. It connects again by itself.
    pub async fn listen(&self, channel: &str, handle: impl Fn(&[u8])) {
        loop {
            if let Ok(mut messages) = self.client.get_async_pubsub().await
                && messages.subscribe(channel).await.is_ok()
            {
                let mut messages = messages.into_on_message();
                while let Some(message) = messages.next().await {
                    handle(message.get_payload_bytes());
                }
            }
            tokio::time::sleep(Duration::from_secs(1)).await;
        }
    }
}
