//! Redis. The app works without it, only slower: a read that fails counts as "not there".
//!
//! Lists hold ids and [`crate::posts`] holds one entry for each post, so a change drops one key.
//! Use [`Cache::fill`] for a copy of the database and [`Cache::set`] for what exists only here.

use std::{
    collections::HashMap,
    sync::{
        Arc, Mutex, Weak,
        atomic::{AtomicI64, AtomicU32, Ordering::Relaxed},
    },
    time::{Duration, Instant},
};

use futures_util::future::join_all;
use redis::{
    AsyncCommands, Client, ErrorKind, FromRedisValue, Pipeline, RedisError, Script,
    aio::{ConnectionManager, ConnectionManagerConfig},
    pipe,
};
use serde::{Serialize, de::DeserializeOwned};
use tokio::sync::OnceCell;

use super::config::Config;

pub const MINUTE: Duration = Duration::from_secs(60);
pub const USUAL: Duration = Duration::from_secs(5 * 60);
pub const DAY: Duration = Duration::from_secs(24 * 60 * 60);

/// A tag must outlive every key in it.
const TAG_LASTS: Duration = Duration::from_secs(48 * 60 * 60);
/// A read that began before a change can end after it, and would then keep the old value. So
/// [`Cache::forget`] leaves a mark for this long, and [`Cache::fill`] does not write while it is there.
const JUST_CHANGED: Duration = Duration::from_secs(5);

/// After this many failures in a row Redis is left alone for a moment, so an outage does not cost
/// every request a timeout.
const FAILURES: u32 = 10;
/// A shorter list is made each time: in a new community the first post must show at once.
const LIST_FROM: usize = 20;
const PAUSE_MILLIS: i64 = 3000;

#[derive(Clone)]
pub struct Cache {
    connection: ConnectionManager,
    client: Client,
    state: Arc<State>,
}

struct State {
    started: Instant,
    failures: AtomicU32,
    paused_until: AtomicI64,
    hits: AtomicI64,
    misses: AtomicI64,
    /// Lists that are being read now.
    reading: Mutex<HashMap<String, Weak<OnceCell<Vec<i64>>>>>,
    fill: Script,
    register: Script,
    count: Script,
}

type Answer<T> = Result<T, RedisError>;

fn changed(key: &str) -> String {
    format!("changed:{key}")
}

/// A sorted set: every key of the tag with the time at which it ends by itself.
fn tag_set(tag: &str) -> String {
    format!("keys:{tag}")
}

impl Cache {
    pub fn connect(config: &Config) -> Answer<Self> {
        let mut url = format!("redis://{}", config.redis_addr);
        if !config.redis_password.is_empty() {
            let password: String = config.redis_password.bytes().map(|byte| format!("%{byte:02x}")).collect();
            url = format!("redis://:{password}@{}", config.redis_addr);
        }
        let client = Client::open(url)?;
        let settings = ConnectionManagerConfig::new()
            .set_connection_timeout(Some(Duration::from_secs(1)))
            .set_response_timeout(Some(Duration::from_secs(1)))
            .set_max_delay(Duration::from_secs(1));
        Ok(Self {
            // Not connected yet: the server also starts without Redis.
            connection: ConnectionManager::new_lazy_with_config(client.clone(), settings)?,
            client,
            state: Arc::new(State {
                started: Instant::now(),
                failures: AtomicU32::new(0),
                paused_until: AtomicI64::new(-1),
                hits: AtomicI64::new(0),
                misses: AtomicI64::new(0),
                reading: Mutex::default(),
                fill: Script::new(
                    "if redis.call('EXISTS', KEYS[2]) == 1 then return 0 end
                     redis.call('SET', KEYS[1], ARGV[1], 'PX', ARGV[2])
                     return 1",
                ),
                // Keys that already ended leave the set here, or the set of a busy tag would only grow.
                register: Script::new(
                    "local ttl = redis.call('PTTL', KEYS[2])
                     if ttl < 0 then ttl = tonumber(ARGV[2]) end
                     redis.call('ZREMRANGEBYSCORE', KEYS[1], '-inf', ARGV[1])
                     redis.call('ZADD', KEYS[1], ARGV[1] + ttl, KEYS[2])
                     return redis.call('PEXPIRE', KEYS[1], ARGV[2])",
                ),
                count: Script::new(
                    "local n = redis.call('INCRBY', KEYS[1], ARGV[1])
                     local left = redis.call('PTTL', KEYS[1])
                     if left < 0 then
                         redis.call('PEXPIRE', KEYS[1], ARGV[2])
                         left = tonumber(ARGV[2])
                     end
                     return {n, left}",
                ),
            }),
        })
    }

    /// Runs a command, unless Redis is down.
    async fn ask<T, F>(&self, command: impl FnOnce(ConnectionManager) -> F) -> Answer<T>
    where
        F: Future<Output = Answer<T>>,
    {
        let now = self.state.started.elapsed().as_millis() as i64;
        if now < self.state.paused_until.load(Relaxed) {
            return Err((ErrorKind::Io, "redis is down, skipped").into());
        }
        let answer = command(self.connection.clone()).await;
        match &answer {
            Err(error) if error.is_io_error() || error.is_timeout() || error.is_connection_dropped() => {
                if self.state.failures.fetch_add(1, Relaxed) + 1 >= FAILURES {
                    self.state.failures.store(0, Relaxed);
                    self.state.paused_until.store(now + PAUSE_MILLIS, Relaxed);
                }
            }
            _ => self.state.failures.store(0, Relaxed),
        }
        answer
    }

    async fn run<T: FromRedisValue>(&self, commands: Pipeline) -> Answer<T> {
        self.ask(async |mut redis| commands.query_async(&mut redis).await).await
    }

    pub async fn ping(&self) -> Answer<()> {
        self.ask(async |mut redis| redis.ping().await).await
    }

    /// Reads that found something and reads that did not, since the last call.
    pub fn take_stats(&self) -> (i64, i64) {
        (self.state.hits.swap(0, Relaxed), self.state.misses.swap(0, Relaxed))
    }

    pub async fn get<T: DeserializeOwned>(&self, key: &str) -> Option<T> {
        let found: Option<Vec<u8>> = self.ask(async |mut redis| redis.get(key).await).await.unwrap_or(None);
        let value = found.and_then(|text| serde_json::from_slice(&text).ok());
        if value.is_some() { &self.state.hits } else { &self.state.misses }.fetch_add(1, Relaxed);
        value
    }

    /// One answer for each key, in the same order.
    pub async fn get_many<T: DeserializeOwned>(&self, keys: &[String]) -> Vec<Option<T>> {
        if keys.is_empty() {
            return Vec::new();
        }
        let found: Vec<Option<Vec<u8>>> =
            self.ask(async |mut redis| redis.mget(keys).await).await.unwrap_or_else(|_| vec![None; keys.len()]);
        let values: Vec<Option<T>> =
            found.into_iter().map(|text| text.and_then(|text| serde_json::from_slice(&text).ok())).collect();
        let hits = values.iter().flatten().count() as i64;
        self.state.hits.fetch_add(hits, Relaxed);
        self.state.misses.fetch_add(keys.len() as i64 - hits, Relaxed);
        values
    }

    /// For what exists only here. Use [`Cache::fill`] for a copy of the database.
    pub async fn set(&self, key: &str, value: &impl Serialize, lasts: Duration) -> Answer<()> {
        let text = encode(value)?;
        self.ask(async |mut redis| redis.pset_ex(key, text, lasts.as_millis() as u64).await).await
    }

    /// False when the key was there already.
    pub async fn set_new(&self, key: &str, value: &impl Serialize, lasts: Duration) -> Answer<bool> {
        let mut command = pipe();
        command.cmd("SET").arg(key).arg(encode(value)?).arg("NX").arg("PX").arg(lasts.as_millis() as u64);
        let (set,): (Option<String>,) = self.run(command).await?;
        Ok(set.is_some())
    }

    pub async fn delete(&self, keys: &[String]) {
        if !keys.is_empty() {
            let _: Answer<()> = self.ask(async |mut redis| redis.del(keys).await).await;
        }
    }

    /// Keeps a copy of what was read from the database.
    pub async fn fill(&self, key: &str, value: &impl Serialize, lasts: Duration) {
        self.fill_many([(key.to_owned(), value)], lasts).await;
    }

    pub async fn fill_many<'a, T: Serialize + 'a>(
        &self,
        entries: impl IntoIterator<Item = (String, &'a T)>,
        lasts: Duration,
    ) {
        let mut commands = pipe();
        // A script inside a pipeline is not loaded by itself after a restart of Redis.
        commands.load_script(&self.state.fill).ignore();
        for (key, value) in entries {
            if let Ok(text) = encode(value) {
                let changed = changed(&key);
                commands
                    .invoke_script(self.state.fill.key(key).key(changed).arg(text).arg(lasts.as_millis() as u64))
                    .ignore();
            }
        }
        let _: Answer<()> = self.run(commands).await;
    }

    /// Reads the copy, or reads the database and keeps a copy.
    pub async fn or_read<T, E, F>(&self, key: &str, lasts: Duration, read: impl FnOnce() -> F) -> Result<T, E>
    where
        T: Serialize + DeserializeOwned,
        F: Future<Output = Result<T, E>>,
    {
        if let Some(found) = self.get(key).await {
            return Ok(found);
        }
        let value = read().await?;
        self.fill(key, &value, lasts).await;
        Ok(value)
    }

    /// A list that many people share. When they all ask at the same moment, one of them reads it.
    pub async fn shared_list<E, F>(&self, key: &str, lasts: Duration, read: impl FnOnce() -> F) -> Result<Vec<i64>, E>
    where
        F: Future<Output = Result<Vec<i64>, E>>,
    {
        if let Some(list) = self.get(key).await {
            return Ok(list);
        }
        let cell = {
            let mut reading = self.state.reading.lock().expect("no panic while locked");
            match reading.get(key).and_then(Weak::upgrade) {
                Some(cell) => cell,
                None => {
                    reading.retain(|_, cell| cell.strong_count() > 0);
                    let cell = Arc::new(OnceCell::new());
                    reading.insert(key.to_owned(), Arc::downgrade(&cell));
                    cell
                }
            }
        };
        // When the reader leaves, the next one in line starts again.
        let list = cell.get_or_try_init(async || {
            let list = read().await?;
            if list.len() >= LIST_FROM {
                let _ = self.set(key, &list, lasts).await;
            }
            Ok(list)
        });
        list.await.cloned()
    }

    /// Drops copies after the database changed.
    pub async fn forget<K: AsRef<str>>(&self, keys: &[K]) {
        if keys.is_empty() {
            return;
        }
        let mut commands = pipe();
        commands.atomic();
        for key in keys {
            commands.pset_ex(changed(key.as_ref()), 1, JUST_CHANGED.as_millis() as u64).ignore();
        }
        commands.del(keys.iter().map(AsRef::as_ref).collect::<Vec<&str>>()).ignore();
        let _: Answer<()> = self.run(commands).await;
    }

    /// For copies that are not written with [`Cache::fill`].
    pub async fn just_changed(&self, key: &str) -> bool {
        self.ask(async |mut redis| redis.exists(changed(key)).await).await.unwrap_or(false)
    }

    /// Adds a key to tags, after the key was written.
    pub async fn tag(&self, key: &str, tags: &[String]) {
        let now = chrono::Utc::now().timestamp_millis();
        for tag in tags {
            let _: Answer<()> = self
                .ask(async |mut redis| {
                    self.state
                        .register
                        .key(tag_set(tag))
                        .key(key)
                        .arg(now)
                        .arg(TAG_LASTS.as_millis() as u64)
                        .invoke_async(&mut redis)
                        .await
                })
                .await;
        }
    }

    /// Forgets every key of the tags.
    pub async fn forget_tags(&self, tags: &[String]) {
        join_all(tags.iter().map(async |tag| {
            let set = tag_set(tag);
            let keys: Answer<Vec<String>> = self.ask(async |mut redis| redis.zrange(&set, 0, -1).await).await;
            if let Ok(keys) = keys {
                self.forget(&keys).await;
                self.delete(&[set]).await;
            }
        }))
        .await;
    }

    /// Adds to a counter that starts again after the window. Returns the count and the time left.
    pub async fn count(&self, key: &str, by: i64, window: Duration) -> Answer<(i64, Duration)> {
        let (count, left): (i64, u64) = self
            .ask(async |mut redis| {
                self.state.count.key(key).arg(by).arg(window.as_millis() as u64).invoke_async(&mut redis).await
            })
            .await?;
        Ok((count, Duration::from_millis(left)))
    }

    /// The same without adding. Nothing counted yet is 0.
    pub async fn counted(&self, key: &str) -> Answer<(i64, Duration)> {
        let mut commands = pipe();
        commands.get(key).pttl(key);
        let (count, left): (Option<i64>, i64) = self.run(commands).await?;
        Ok((count.unwrap_or(0), Duration::from_millis(left.max(0) as u64)))
    }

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
        use futures_util::StreamExt;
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

    /// Deletes every key that starts with none of the prefixes.
    pub async fn clear_except(&self, keep: &[&str]) -> Answer<()> {
        let mut cursor = 0u64;
        loop {
            let mut scan = pipe();
            scan.cmd("SCAN").arg(cursor).arg("COUNT").arg(1000);
            let ((next, mut keys),): ((u64, Vec<String>),) = self.run(scan).await?;
            keys.retain(|key| !keep.iter().any(|prefix| key.starts_with(prefix)));
            if !keys.is_empty() {
                self.ask(async |mut redis| redis.unlink::<_, ()>(keys).await).await?;
            }
            cursor = next;
            if cursor == 0 {
                return Ok(());
            }
        }
    }
}

fn encode(value: &impl Serialize) -> Answer<Vec<u8>> {
    serde_json::to_vec(value).map_err(|_| (ErrorKind::Client, "value is not JSON").into())
}

/// Entries of many keys by key, without the ones that were not there.
pub fn found<K: std::hash::Hash + Eq + Copy, T>(ids: &[K], values: Vec<Option<T>>) -> HashMap<K, T> {
    ids.iter().copied().zip(values).filter_map(|(id, value)| Some((id, value?))).collect()
}
