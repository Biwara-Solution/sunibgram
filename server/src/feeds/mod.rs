//! Feeds that students make from topics and people. The posts are found when the feed is read.

use std::collections::HashSet;

use axum::{
    Json, Router,
    extract::State,
    routing::{get, post, put},
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::{PgConnection, types::Json as Stored};

use crate::{
    app::App,
    core::{
        error::{Error, Result, forbidden, internal, invalid, not_found, refused_by},
        http::{Cursor, Json as Body, Me, Path, Query},
        text,
    },
    people::{self, PersonView},
    posts::{
        POST,
        list::{self, Filter},
        view::{self, Answer},
    },
};

const MOST: i64 = 20;
const TOPICS_MOST: usize = 5;
const PEOPLE_MOST: usize = 50;
const NAME_MOST: usize = 40;
const TOPIC_LETTERS: std::ops::RangeInclusive<usize> = 2..=40;
/// Every feed a student can have, plus Following and My faculty.
const ORDER_MOST: usize = 2 * MOST as usize + 2;

pub fn routes() -> Router<App> {
    Router::new()
        .route("/feeds", get(mine).post(create))
        .route("/feeds/order", put(set_order))
        .route("/feeds/{id}", get(one).put(change).delete(delete))
        .route("/feeds/{id}/threads", get(posts))
        .route("/feeds/{id}/add", post(add).delete(remove))
}

// Rules -----------------------------------------------------------------------------------------

#[derive(Deserialize)]
struct Sent {
    #[serde(default)]
    name: String,
    #[serde(default)]
    topics: Vec<String>,
    #[serde(default)]
    people: Vec<i64>,
    #[serde(default)]
    is_public: bool,
}

fn one_space(words: &str) -> String {
    words.split_whitespace().collect::<Vec<_>>().join(" ")
}

impl Sent {
    fn clean(mut self) -> Result<Self> {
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

// Reading ---------------------------------------------------------------------------------------

#[derive(Serialize)]
struct Feed {
    id: i64,
    owner_id: i64,
    owner_name: String,
    name: String,
    topics: Vec<String>,
    is_public: bool,
    /// The reader added this feed of someone else.
    added: bool,
}

/// The feeds of the viewer and those they added, or with `only` that one feed. A feed of someone else is
/// there while it is public, its owner stays and neither blocked the other.
async fn open(app: &App, viewer: i64, only: Option<i64>) -> Result<Vec<Feed>> {
    let mut feeds = sqlx::query_as!(
        Feed,
        r#"SELECT f.feed_id AS id, f.user_id AS owner_id, u.user_name AS owner_name, f.name, f.topics, f.is_public,
            EXISTS (SELECT 1 FROM feed_followers a WHERE a.feed_id = f.feed_id AND a.user_id = $1) AS "added!"
        FROM feeds f JOIN users u ON u.user_id = f.user_id AND u.delete_after IS NULL
        WHERE (f.user_id = $1 OR f.is_public) AND CASE
            WHEN $2::bigint IS NULL THEN f.user_id = $1
                OR f.feed_id IN (SELECT feed_id FROM feed_followers WHERE user_id = $1)
            ELSE f.feed_id = $2 END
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

async fn find(app: &App, viewer: i64, id: i64) -> Result<Feed> {
    open(app, viewer, Some(id)).await?.pop().ok_or_else(feed_not_found)
}

/// Refuses when the feed is not there, or belongs to someone else.
async fn own(app: &App, me: i64, id: i64) -> Result<()> {
    if find(app, me, id).await?.owner_id != me {
        return Err(forbidden("not_your_feed", "forbidden"));
    }
    Ok(())
}

/// Whose posts a feed shows, without those who are leaving.
async fn people_of(app: &App, feed: i64) -> Result<Vec<i64>> {
    Ok(sqlx::query_scalar!(
        "SELECT u.user_id FROM feed_people p JOIN users u ON u.user_id = p.user_id AND u.delete_after IS NULL
        WHERE p.feed_id = $1 ORDER BY u.user_id",
        feed
    )
    .fetch_all(&app.read)
    .await?)
}

async fn mine(State(app): State<App>, me: Me) -> Result<Json<Value>> {
    let feeds = open(&app, me.id, None).await?;
    let order = sqlx::query_scalar!(
        r#"SELECT feed_order AS "order: Stored<Vec<String>>" FROM user_settings WHERE user_id = $1"#,
        me.id
    )
    .fetch_optional(&app.write)
    .await?;
    Ok(Json(json!({ "data": feeds, "order": order.map(|order| order.0).unwrap_or_default() })))
}

#[derive(Serialize)]
struct Opened {
    #[serde(flatten)]
    feed: Feed,
    people_count: usize,
    /// Only the owner gets the names.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    people: Vec<PersonView>,
}

async fn one(State(app): State<App>, me: Me, Path(id): Path<i64>) -> Result<Json<Opened>> {
    let feed = find(&app, me.id, id).await?;
    let ids = people_of(&app, id).await?;
    let people = if feed.owner_id == me.id { people::views(&app, &ids).await? } else { Vec::new() };
    Ok(Json(Opened { feed, people_count: ids.len(), people }))
}

async fn posts(State(app): State<App>, me: Me, Path(id): Path<i64>, Query(at): Query<Cursor>) -> Result<Json<Answer>> {
    let feed = find(&app, me.id, id).await?;
    let people = people_of(&app, id).await?;
    // Without a topic and a person the filter would let every post through.
    if feed.topics.is_empty() && people.is_empty() {
        return Ok(Json(view::page(&app, me.id, Default::default()).await?));
    }
    let filter = Filter { topics: feed.topics, or_by: people, kinds: vec![POST], ..Filter::default() };
    list::answer(&app, me.id, filter, &at).await
}

// Changing --------------------------------------------------------------------------------------

/// Locks the person, so two requests at once cannot both take the last place.
async fn check_room(change: &mut PgConnection, me: i64) -> Result<()> {
    sqlx::query!("SELECT user_id FROM users WHERE user_id = $1 FOR NO KEY UPDATE", me)
        .fetch_optional(&mut *change)
        .await?;
    let feeds = sqlx::query_scalar!(
        r#"SELECT (SELECT count(*) FROM feeds WHERE user_id = $1)
            + (SELECT count(*) FROM feed_followers a
                JOIN feeds f ON f.feed_id = a.feed_id AND f.is_public AND f.user_id <> $1
                WHERE a.user_id = $1) AS "feeds!""#,
        me
    )
    .fetch_one(change)
    .await?;
    if feeds >= MOST {
        return Err(invalid("feed_limit", "feed limit reached"));
    }
    Ok(())
}

fn name_refused(error: sqlx::Error) -> Error {
    match refused_by(&error) {
        Some("uq_feeds_user_name") => invalid("feed_name_taken", "feed name already exists"),
        _ => internal(error),
    }
}

/// Makes a feed, or changes the one with this id.
async fn save(app: &App, me: i64, id: Option<i64>, sent: Sent) -> Result<Json<Value>> {
    let sent = sent.clean()?;
    if let Some(id) = id {
        own(app, me, id).await?;
    }
    let blocked = people::blocked_among(app, me, &sent.people).await?;
    let mut change = app.write.begin().await?;
    let id = match id {
        None => {
            check_room(&mut change, me).await?;
            sqlx::query_scalar!(
                "INSERT INTO feeds (user_id, name, topics, is_public) VALUES ($1, $2, $3, $4) RETURNING feed_id",
                me,
                sent.name,
                &sent.topics,
                sent.is_public
            )
            .fetch_one(&mut *change)
            .await
            .map_err(name_refused)?
        }
        Some(id) => {
            sqlx::query!(
                "UPDATE feeds SET name = $3, topics = $4, is_public = $5 WHERE feed_id = $1 AND user_id = $2",
                id,
                me,
                sent.name,
                &sent.topics,
                sent.is_public
            )
            .execute(&mut *change)
            .await
            .map_err(name_refused)?;
            sqlx::query!("DELETE FROM feed_people WHERE feed_id = $1", id).execute(&mut *change).await?;
            id
        }
    };
    sqlx::query!(
        "INSERT INTO feed_people (feed_id, user_id)
        SELECT $1, user_id FROM users WHERE user_id = ANY($2) AND user_id <> ALL($3) AND delete_after IS NULL",
        id,
        &sent.people,
        &blocked
    )
    .execute(&mut *change)
    .await?;
    change.commit().await?;
    Ok(Json(json!({ "id": id })))
}

async fn create(State(app): State<App>, me: Me, Body(sent): Body<Sent>) -> Result<Json<Value>> {
    save(&app, me.id, None, sent).await
}

async fn change(State(app): State<App>, me: Me, Path(id): Path<i64>, Body(sent): Body<Sent>) -> Result<Json<Value>> {
    save(&app, me.id, Some(id), sent).await
}

fn done(message: &str) -> Result<Json<Value>> {
    Ok(Json(json!({ "message": message })))
}

async fn delete(State(app): State<App>, me: Me, Path(id): Path<i64>) -> Result<Json<Value>> {
    own(&app, me.id, id).await?;
    sqlx::query!("DELETE FROM feeds WHERE feed_id = $1 AND user_id = $2", id, me.id).execute(&app.write).await?;
    done("feed deleted successfully")
}

async fn add(State(app): State<App>, me: Me, Path(id): Path<i64>) -> Result<Json<Value>> {
    let feed = find(&app, me.id, id).await?;
    if feed.owner_id != me.id && !feed.added {
        let mut change = app.write.begin().await?;
        check_room(&mut change, me.id).await?;
        sqlx::query!("INSERT INTO feed_followers (user_id, feed_id) VALUES ($1, $2) ON CONFLICT DO NOTHING", me.id, id)
            .execute(&mut *change)
            .await?;
        change.commit().await?;
    }
    done("feed added successfully")
}

/// Also works when the owner made the feed private again.
async fn remove(State(app): State<App>, me: Me, Path(id): Path<i64>) -> Result<Json<Value>> {
    sqlx::query!("DELETE FROM feed_followers WHERE user_id = $1 AND feed_id = $2", me.id, id)
        .execute(&app.write)
        .await?;
    done("feed removed successfully")
}

#[derive(Deserialize)]
struct Order {
    order: Vec<String>,
}

fn check_order(order: &[String]) -> Result<()> {
    if order.len() > ORDER_MOST {
        return Err(invalid("too_many_feeds", "too many feeds"));
    }
    if order.iter().any(|key| key.len() > 20) {
        return Err(invalid("bad_request", "invalid feed"));
    }
    Ok(())
}

async fn set_order(State(app): State<App>, me: Me, Body(sent): Body<Order>) -> Result<Json<Value>> {
    check_order(&sent.order)?;
    sqlx::query!("UPDATE user_settings SET feed_order = $2 WHERE user_id = $1", me.id, json!(sent.order))
        .execute(&app.write)
        .await?;
    done("order saved successfully")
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

    #[test]
    fn a_feed_has_limits() {
        for (name, wrong) in [
            ("empty", sent("Empty", &["#"], &[])),
            ("no name", sent(" ", &["aa"], &[])),
            ("a long name", sent(&"a".repeat(41), &["aa"], &[])),
            ("a topic of one letter", sent("C", &["c"], &[])),
            ("six topics", sent("Six", &["aa", "bb", "cc", "dd", "ee", "ff"], &[])),
            ("51 people", sent("All", &[], &(1..=51).collect::<Vec<_>>())),
        ] {
            assert!(wrong.clean().is_err(), "{name}");
        }
        assert!(check_order(&vec!["1".to_owned(); ORDER_MOST]).is_ok());
        assert!(check_order(&vec!["1".to_owned(); ORDER_MOST + 1]).is_err());
        assert!(check_order(&["a".repeat(21)]).is_err());
    }
}
