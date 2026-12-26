use crate::{
    app::App,
    features::people,
    platform::{
        error::{Error, Result, forbidden, invalid, not_found},
        text,
    },
};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

pub(super) const MOST: i64 = 20;

const TOPICS_MOST: usize = 5;

const PEOPLE_MOST: usize = 50;

const NAME_MOST: usize = 40;

const TOPIC_LETTERS: std::ops::RangeInclusive<usize> = 2..=40;

#[derive(Deserialize)]
pub(super) struct Sent {
    #[serde(default)]
    pub(super) name: String,
    #[serde(default)]
    pub(super) topics: Vec<String>,
    #[serde(default)]
    pub(super) people: Vec<i64>,
    #[serde(default)]
    pub(super) is_public: bool,
}

fn one_space(words: &str) -> String {
    words.split_whitespace().collect::<Vec<_>>().join(" ")
}

impl Sent {
    pub(super) fn clean(mut self) -> Result<Self> {
        self.name = one_space(&self.name);
        if self.name.is_empty() {
            return Err(invalid("name_required", "feed name is required"));
        }
        if text::length(&self.name) > NAME_MOST {
            return Err(invalid("name_too_long", "feed name is too long"));
        }
        let mut seen = HashSet::new();
        let mut topics = Vec::new();
        for topic in &self.topics {
            let topic = one_space(topic.trim().trim_start_matches('#')).to_lowercase();
            if topic.is_empty() || !seen.insert(topic.clone()) {
                continue;
            }
            if !TOPIC_LETTERS.contains(&text::length(&topic)) {
                return Err(invalid("topic_length", "a feed topic has 2 to 40 characters"));
            }
            topics.push(topic);
        }
        self.topics = topics;
        if self.topics.len() > TOPICS_MOST {
            return Err(invalid("too_many_topics", "a feed has up to 5 topics"));
        }
        self.people.sort_unstable();
        self.people.dedup();
        if self.people.len() > PEOPLE_MOST {
            return Err(invalid("too_many_people", "a feed has up to 50 people"));
        }
        if self.topics.is_empty() && self.people.is_empty() {
            return Err(invalid("feed_empty", "a feed needs a topic or a person"));
        }
        Ok(self)
    }
}

fn feed_not_found() -> Error {
    not_found("feed_not_found", "feed not found")
}

#[derive(Serialize)]
pub(super) struct Feed {
    pub(super) id: i64,
    pub(super) owner_id: i64,
    pub(super) owner_name: String,
    pub(super) name: String,
    pub(super) topics: Vec<String>,
    pub(super) is_public: bool,
    /// The reader added this feed of someone else.
    pub(super) added: bool,
}

/// The feeds of the viewer and those they added, or with `only` that one feed. A feed of someone else is
/// there while it is public, its owner stays and neither blocked the other.
pub(super) async fn open(app: &App, viewer: i64, only: Option<i64>) -> Result<Vec<Feed>> {
    let mut feeds = sqlx::query_as!(
        Feed,
        r#"SELECT f.feed_id AS id, f.user_id AS owner_id, u.user_name AS owner_name, f.name, f.topics, f.is_public,
            EXISTS (SELECT 1 FROM feed_followers a WHERE a.feed_id = f.feed_id AND a.user_id = $1) AS "added!"
        FROM feeds f JOIN users u ON u.user_id = f.user_id AND u.delete_after IS NULL
        WHERE (f.user_id = $1 OR f.is_public) AND f.feed_id = ANY(ARRAY(
            SELECT $2::bigint WHERE $2 IS NOT NULL
            UNION SELECT feed_id FROM feeds WHERE user_id = $1 AND $2 IS NULL
            UNION SELECT feed_id FROM feed_followers WHERE user_id = $1 AND $2 IS NULL))
        ORDER BY f.feed_id"#,
        viewer,
        only
    )
    .fetch_all(&app.write)
    .await?;
    let owners: Vec<i64> = feeds.iter().map(|feed| feed.owner_id).collect();
    let blocked = people::blocked_among(app, viewer, &owners).await?;
    feeds.retain(|feed| !blocked.contains(&feed.owner_id));
    Ok(feeds)
}

pub(super) async fn find(app: &App, viewer: i64, id: i64) -> Result<Feed> {
    open(app, viewer, Some(id)).await?.pop().ok_or_else(feed_not_found)
}

/// Refuses when the feed is not there, or belongs to someone else.
pub(super) async fn own(app: &App, me: i64, id: i64) -> Result<()> {
    if find(app, me, id).await?.owner_id != me {
        return Err(forbidden("not_your_feed", "forbidden"));
    }
    Ok(())
}

/// Whose posts a feed shows, without those who are leaving.
pub(super) async fn people_of(app: &App, feed: i64) -> Result<Vec<i64>> {
    Ok(sqlx::query_scalar!(
        "SELECT u.user_id FROM feed_people p JOIN users u ON u.user_id = p.user_id AND u.delete_after IS NULL
        WHERE p.feed_id = $1 ORDER BY u.user_id",
        feed
    )
    .fetch_all(&app.read)
    .await?)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sent(name: &str, topics: &[&str], people: &[i64]) -> Sent {
        let topics = topics.iter().map(|topic| topic.to_string()).collect();
        Sent { name: name.into(), topics, people: people.to_vec(), is_public: false }
    }

    #[test]
    fn a_feed_is_cleaned() {
        let feed = sent("  Lab   reports ", &["#Lab", "lab", "C++", " "], &[5, 3, 5]).clean().unwrap();
        assert_eq!(feed.name, "Lab reports");
        assert_eq!(feed.topics, ["lab", "c++"]);
        assert_eq!(feed.people, [3, 5]);
    }
}
