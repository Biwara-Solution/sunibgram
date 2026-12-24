//! Copies of the database, and how they never show an old value.
//!
//! A reader who finds no copy gets a [`Ticket`] before it asks the database. A change writes a new mark, and
//! a copy is only kept when the mark is still the one on the ticket. So a slow reader cannot bring back what
//! a change just removed. When Redis does not answer, [`Cache::forget`] tries again until it does.

use super::{Answer, Cache, encode};
use redis::{AsyncCommands, pipe};
use serde::{Serialize, de::DeserializeOwned};
use std::{
    collections::HashMap,
    sync::{Arc, Weak, atomic::Ordering::Relaxed},
    time::{Duration, Instant},
};
use tokio::sync::OnceCell;

/// A mark must be there longer than any request takes.
const MARK_LASTS: Duration = Duration::from_secs(60);
/// The version of a tag must outlive every list that has it in its name.
const VERSION_LASTS: Duration = Duration::from_secs(48 * 60 * 60);
/// No copy is older than this, so after it there is nothing left to forget.
const LONGEST_COPY: Duration = Duration::from_secs(11 * 60);
const TRY_AGAIN: Duration = Duration::from_millis(500);
/// How many copies are forgotten in one command.
const AT_ONCE: usize = 500;
/// A shorter list is made each time: in a new community the first post must show at once.
const LIST_FROM: usize = 20;

/// The marks of copies that were not there, from before the database was asked.
#[derive(Default)]
pub struct Ticket(HashMap<String, String>);

fn mark(key: &str) -> String {
    format!("mark:{key}")
}

fn version(tag: &str) -> String {
    format!("version:{tag}")
}

fn random() -> String {
    format!("{:016x}", rand::random::<u64>())
}

impl Cache {
    /// One answer for each key in the same order, and the ticket to keep those that were not there.
    pub async fn look<T: DeserializeOwned>(&self, keys: &[String]) -> (Vec<Option<T>>, Ticket) {
        if keys.is_empty() {
            return Default::default();
        }
        let owed = self.owes(keys);
        let found: Answer<Vec<Option<Vec<u8>>>> = self.ask(async |mut redis| redis.mget(keys).await).await;
        let Ok(found) = found else {
            self.state.misses.fetch_add(keys.len() as i64, Relaxed);
            return (keys.iter().map(|_| None).collect(), Ticket::default());
        };
        let values: Vec<Option<T>> = found
            .into_iter()
            .zip(&owed)
            .map(|(text, owed)| text.filter(|_| !owed).and_then(|text| serde_json::from_slice(&text).ok()))
            .collect();
        let missing: Vec<&String> = keys
            .iter()
            .zip(&values)
            .zip(&owed)
            .filter(|((_, value), owed)| value.is_none() && !**owed)
            .map(|((key, _), _)| key)
            .collect();
        let misses = values.iter().filter(|value| value.is_none()).count() as i64;
        self.state.hits.fetch_add(keys.len() as i64 - misses, Relaxed);
        self.state.misses.fetch_add(misses, Relaxed);
        if missing.is_empty() {
            return (values, Ticket::default());
        }
        let marks: Vec<String> = missing.iter().map(|key| mark(key)).collect();
        let marks: Answer<Vec<Option<String>>> = self.ask(async |mut redis| redis.mget(marks).await).await;
        let ticket = marks.map_or_else(
            |_| Ticket::default(),
            |marks| {
                Ticket(missing.into_iter().cloned().zip(marks.into_iter().map(Option::unwrap_or_default)).collect())
            },
        );
        (values, ticket)
    }

    /// Keeps what was read from the database, except what changed since the ticket was given.
    pub async fn fill<'a, T: Serialize + 'a>(
        &self,
        ticket: &Ticket,
        entries: impl IntoIterator<Item = (String, &'a T)>,
        lasts: Duration,
    ) {
        let mut commands = pipe();
        // A script inside a pipeline is not loaded by itself after a restart of Redis.
        commands.load_script(&self.state.fill).ignore();
        let mut any = false;
        for (key, value) in entries {
            if let (Some(seen), Ok(text)) = (ticket.0.get(&key), encode(value)) {
                let mark = mark(&key);
                let lasts = lasts.as_millis() as u64;
                commands.invoke_script(self.state.fill.key(key).key(mark).arg(seen).arg(text).arg(lasts)).ignore();
                any = true;
            }
        }
        if any {
            let _: Answer<()> = self.run(commands).await;
        }
    }

    /// Reads the copy, or reads the database and keeps a copy.
    pub async fn or_read<T, E, F>(&self, key: &str, lasts: Duration, read: impl FnOnce() -> F) -> Result<T, E>
    where
        T: Serialize + DeserializeOwned,
        F: Future<Output = Result<T, E>>,
    {
        let (mut found, ticket) = self.look(&[key.to_owned()]).await;
        if let Some(found) = found.pop().flatten() {
            return Ok(found);
        }
        let value = read().await?;
        self.fill(&ticket, [(key.to_owned(), &value)], lasts).await;
        Ok(value)
    }

    /// Reads a list that belongs to tags, or makes it. The versions of the tags are in its name, so after
    /// [`Cache::forget_tags`] nobody finds it any more.
    pub async fn tagged<T, E, F>(
        &self,
        key: &str,
        tags: &[String],
        lasts: Duration,
        read: impl FnOnce() -> F,
    ) -> Result<T, E>
    where
        T: Serialize + DeserializeOwned,
        F: Future<Output = Result<T, E>>,
    {
        let Some(name) = self.name_now(key, tags).await else { return read().await };
        if let Some(found) = self.get(&name).await {
            return Ok(found);
        }
        let value = read().await?;
        let _ = self.set(&name, &value, lasts).await;
        Ok(value)
    }

    /// None when Redis is down, or does not know yet that a tag changed.
    async fn name_now(&self, key: &str, tags: &[String]) -> Option<String> {
        let tags: Vec<String> = tags.iter().map(|tag| version(tag)).collect();
        if self.owes(&tags).contains(&true) {
            return None;
        }
        let mut commands = pipe();
        commands.load_script(&self.state.version).ignore();
        for tag in &tags {
            commands.invoke_script(self.state.version.key(tag).arg(random()).arg(VERSION_LASTS.as_millis() as u64));
        }
        let versions: Vec<String> = self.run(commands).await.ok()?;
        Some(format!("{key}:{}", versions.join(":")))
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
        let keys: Vec<String> = keys.iter().map(|key| key.as_ref().to_owned()).collect();
        for keys in keys.chunks(AT_ONCE) {
            if self.try_forget(keys).await.is_err() {
                self.owe(keys);
            }
        }
    }

    /// Drops every list of the tags.
    pub async fn forget_tags(&self, tags: &[String]) {
        self.forget(&tags.iter().map(|tag| version(tag)).collect::<Vec<_>>()).await;
    }

    async fn try_forget(&self, keys: &[String]) -> Answer<()> {
        let mut commands = pipe();
        commands.atomic();
        for key in keys {
            commands.pset_ex(mark(key), random(), MARK_LASTS.as_millis() as u64).ignore();
        }
        commands.del(keys).ignore();
        self.run(commands).await
    }

    /// Which copies are old, although Redis still has them. Ask before you read them: afterwards they can be
    /// forgotten already, and the old copy that was read looks fine.
    fn owes(&self, keys: &[String]) -> Vec<bool> {
        let owed = self.state.owed.lock().expect("no panic while locked");
        keys.iter().map(|key| owed.contains_key(key)).collect()
    }

    /// Remembers what Redis did not hear, and tells it when it is back. Until then nobody reads these copies.
    fn owe(&self, keys: &[String]) {
        let mut owed = self.state.owed.lock().expect("no panic while locked");
        let is_first = owed.is_empty();
        owed.extend(keys.iter().map(|key| (key.clone(), Instant::now())));
        drop(owed);
        if is_first {
            tracing::warn!("Redis does not answer: old copies are forgotten when it is back");
            tokio::spawn(self.clone().pay());
        }
    }

    async fn pay(self) {
        loop {
            tokio::time::sleep(TRY_AGAIN).await;
            let batch: Vec<(String, Instant)> = {
                let mut owed = self.state.owed.lock().expect("no panic while locked");
                owed.retain(|_, since| since.elapsed() < LONGEST_COPY);
                if owed.is_empty() {
                    return;
                }
                owed.iter().take(AT_ONCE).map(|(key, since)| (key.clone(), *since)).collect()
            };
            let keys: Vec<String> = batch.iter().map(|(key, _)| key.clone()).collect();
            if self.try_forget(&keys).await.is_ok() {
                let mut owed = self.state.owed.lock().expect("no panic while locked");
                for (key, since) in batch {
                    // A change that failed while this was sent is newer.
                    if owed.get(&key) == Some(&since) {
                        owed.remove(&key);
                    }
                }
                if owed.is_empty() {
                    return;
                }
            }
        }
    }
}

/// Entries of many keys by key, without the ones that were not there.
pub fn found<K: std::hash::Hash + Eq + Copy, T>(ids: &[K], values: Vec<Option<T>>) -> HashMap<K, T> {
    ids.iter().copied().zip(values).filter_map(|(id, value)| Some((id, value?))).collect()
}
