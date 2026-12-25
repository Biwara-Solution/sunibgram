//! Redis. The app works without it, only slower: a read that fails counts as "not there".
//!
//! Lists hold ids, and [`crate::features::posts`] holds one entry for each post, so a change drops one key.
//! Copies of the database are in [`copies`]. [`Cache::set`] is for what exists only here.

mod copies;
mod queues;

use std::{
    collections::HashMap,
    sync::{
        Arc, Mutex, Weak,
        atomic::{AtomicI64, AtomicU32, Ordering::Relaxed},
    },
    time::{Duration, Instant},
};

use redis::{
    AsyncCommands, Client, ErrorKind, FromRedisValue, Pipeline, RedisError, Script,
    aio::{ConnectionManager, ConnectionManagerConfig},
    pipe,
};
use serde::{Serialize, de::DeserializeOwned};
use tokio::{sync::OnceCell, time::timeout};

pub use self::copies::{Ticket, found};
use super::config::Config;

pub const MINUTE: Duration = Duration::from_secs(60);
pub const USUAL: Duration = Duration::from_secs(5 * 60);
pub const DAY: Duration = Duration::from_secs(24 * 60 * 60);

/// After this many failures in a row Redis counts as down, so an outage does not cost every request a timeout.
/// Then one caller after each pause tries whether it is back.
const FAILURES: u32 = 10;
const PAUSE_MILLIS: i64 = 1000;
/// Also covers a new connection. Without it a command waits until the connection gave up all its tries.
const LONGEST_WAIT: Duration = Duration::from_secs(1);

#[derive(Clone)]
pub struct Cache {
    connection: ConnectionManager,
    client: Client,
    state: Arc<State>,
}

struct State {
    started: Instant,
    failures: AtomicU32,
    /// 0 while Redis works.
    paused_until: AtomicI64,
    hits: AtomicI64,
    misses: AtomicI64,
    /// Lists that are being read now.
    reading: Mutex<HashMap<String, Weak<OnceCell<Vec<i64>>>>>,
    /// Copies that Redis could not be told to forget yet, and when they became old.
    owed: Mutex<HashMap<String, Instant>>,
    fill: Script,
    version: Script,
    count: Script,
}

type Answer<T> = Result<T, RedisError>;

impl Cache {
    pub fn connect(config: &Config) -> Answer<Self> {
        let mut url = format!("redis://{}", config.redis_addr);
        if !config.redis_password.is_empty() {
            let password: String = config.redis_password.bytes().map(|byte| format!("%{byte:02x}")).collect();
            url = format!("redis://:{password}@{}", config.redis_addr);
        }
        let client = Client::open(url)?;
        let settings = ConnectionManagerConfig::new()
            .set_connection_timeout(Some(LONGEST_WAIT))
            .set_response_timeout(Some(LONGEST_WAIT))
            .set_max_delay(Duration::from_secs(1));
        Ok(Self {
            // Not connected yet: the server also starts without Redis.
            connection: ConnectionManager::new_lazy_with_config(client.clone(), settings)?,
            client,
            state: Arc::new(State {
                started: Instant::now(),
                failures: AtomicU32::new(0),
                paused_until: AtomicI64::new(0),
                hits: AtomicI64::new(0),
                misses: AtomicI64::new(0),
                reading: Mutex::default(),
                owed: Mutex::default(),
                fill: Script::new(
                    "if (redis.call('GET', KEYS[2]) or '') ~= ARGV[1] then return 0 end
                     redis.call('SET', KEYS[1], ARGV[2], 'PX', ARGV[3])
                     return 1",
                ),
                version: Script::new(
                    "local version = redis.call('GET', KEYS[1])
                     if not version then
                         version = ARGV[1]
                         redis.call('SET', KEYS[1], version, 'PX', ARGV[2])
                     end
                     return version",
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
        let State { started, failures, paused_until, .. } = &*self.state;
        let pause = || started.elapsed().as_millis() as i64 + PAUSE_MILLIS;
        let until = paused_until.load(Relaxed);
        let is_down = until > 0;
        if is_down
            && (pause() - PAUSE_MILLIS < until
                || paused_until.compare_exchange(until, pause(), Relaxed, Relaxed).is_err())
        {
            return Err((ErrorKind::Io, "redis is down, skipped").into());
        }
        let answer = timeout(LONGEST_WAIT, command(self.connection.clone()))
            .await
            .unwrap_or_else(|_| Err((ErrorKind::Io, "redis did not answer in time").into()));
        match &answer {
            Err(error) if error.is_io_error() || error.is_timeout() || error.is_connection_dropped() => {
                if is_down || failures.fetch_add(1, Relaxed) + 1 >= FAILURES {
                    paused_until.store(pause(), Relaxed);
                }
            }
            _ => {
                failures.store(0, Relaxed);
                paused_until.store(0, Relaxed);
            }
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

    /// For what exists only here. A copy of the database needs a [`Ticket`].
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

    /// Adds to a counter that starts again after the window. Returns the count and the time left.
    pub async fn count(&self, key: &str, by: i64, window: Duration) -> Answer<(i64, Duration)> {
        let (count, left): (i64, u64) = self
            .ask(async |mut redis| {
                self.state.count.key(key).arg(by).arg(window.as_millis() as u64).invoke_async(&mut redis).await
            })
            .await?;
        Ok((count, Duration::from_millis(left)))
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
