//! Every number that shapes For you. For each post the feed guesses what the student will do, multiplies
//! each guess by what that action is worth, and lowers the sum with age and with every time the student
//! already saw the post. `docs/feed_algorithm.md` explains it in words.

use std::collections::HashMap;

use chrono::{DateTime, TimeDelta, Utc};
use serde::{Deserialize, Serialize};

pub const MOST_POSTS: usize = 500;
pub const MOST_AGE: TimeDelta = TimeDelta::days(7);
pub const OWN_FIRST: TimeDelta = TimeDelta::minutes(15);
pub const MOST_SEEN: i32 = 3;
const HALF_LIFE: f64 = 12.0; // hours
const AUTHOR_GAP: usize = 4; // the same person again after three others
const SEEN_FACTOR: [f64; MOST_SEEN as usize] = [1.0, 0.35, 0.1];

const NEW_VOICE_PLACE: usize = 5;
const NEW_VOICE_AGE: TimeDelta = TimeDelta::hours(6);
const NEW_VOICE_VIEWS: f64 = 30.0;

const WORTH_REPLY: f64 = 8.0;
const WORTH_SHARE: f64 = 5.0;
const WORTH_FOLLOW: f64 = 5.0;
const WORTH_SAVE: f64 = 4.0;
const WORTH_PROFILE: f64 = 2.0;
const WORTH_TIME: f64 = 2.0;
const WORTH_LIKE: f64 = 1.0;
const COST_SKIP: f64 = 3.0;
const COST_HIDE: f64 = 8.0;
const COST_REPORT: f64 = 20.0;

// What the student did, looking back 12 weeks. Newer actions count more.
pub const HISTORY_AGE: TimeDelta = TimeDelta::weeks(12);
pub const POINTS_REPLY: i32 = 3;
pub const POINTS_SHARE: i32 = 2;
pub const POINTS_LIKE: i32 = 1;
pub const POINTS_STAY: f64 = 1.0;
pub const POINTS_PASS: f64 = -0.1;
pub const STAY_SECONDS: i32 = 10;
pub const LAST_15_MINUTES: f64 = 2.0;
pub const LAST_HOUR: f64 = 1.75;
pub const LAST_WEEK: f64 = 1.5;
pub const LAST_MONTH: f64 = 1.25;

const HALF_CLOSENESS: f64 = 10.0;
const HALF_INTEREST: f64 = 8.0;
const HALF_SHARED_BY: f64 = 2.0;
const OFTEN_REPLIES: f64 = 3.0;
const VIEWS_ASSUMED: f64 = 40.0;

/// One post in the pool. The counts belong to the post behind a repost.
#[derive(Clone, sqlx::FromRow, Deserialize)]
pub struct Candidate {
    pub thread_id: i64,
    pub user_id: i64,
    pub repost_of: Option<i64>,
    /// "c" with the id of its community and "h" with the id of each hashtag, separated by a space.
    pub topics: String,
    pub created_at: DateTime<Utc>,
    pub likes: f64,
    pub replies: f64,
    pub shares: f64,
    pub saves: f64,
    pub views: f64,
    pub reports: f64,
    pub liked_by_followed: i64,
    pub seen: i32,
    pub followed: bool,
    pub same_faculty: bool,
    pub same_campus: bool,
    pub in_my_community: bool,
    pub popular: bool,
}

#[derive(Clone, Copy, Default, Deserialize)]
pub struct Done {
    pub points: f64,
    pub replies: f64,
}

/// What the student did before: points per person ("p" and the id) and per topic, and what they marked
/// Not interested ("x" before the same keys).
pub type History = HashMap<String, Done>;

#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Why {
    /// The student often answers this person.
    Replies,
    Community,
    Following,
    /// `count` people the student follows liked it.
    Friends,
    Faculty,
    Popular,
    New,
}

/// The line a student reads under "Why you see this".
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Reason {
    pub kind: Why,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub count: i64,
}

fn is_zero(count: &i64) -> bool {
    *count == 0
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Ranked {
    pub id: i64,
    pub reason: Reason,
}

fn chance(x: f64) -> f64 {
    1.0 / (1.0 + (-x).exp())
}

/// Goes from 0 to 1 and is a half when x equals half.
fn part_of(x: f64, half: f64) -> f64 {
    x / (x + half)
}

impl Candidate {
    pub fn value(&self, history: &History) -> f64 {
        let person = format!("p{}", self.user_id);
        let mut hidden = f64::from(history.contains_key(&format!("x{person}")));
        let mut topic_points = 0.0;
        for topic in self.topics.split_whitespace() {
            topic_points += history.get(topic).map_or(0.0, |done| done.points);
            if history.contains_key(&format!("x{topic}")) {
                hidden = 1.0;
            }
        }
        let close = part_of(history.get(&person).map_or(0.0, |done| done.points), HALF_CLOSENESS);
        let interest = part_of(topic_points.max(0.0), HALF_INTEREST);
        let friends = part_of(self.liked_by_followed as f64, HALF_SHARED_BY);
        let place = match (self.same_faculty, self.same_campus) {
            (true, _) => 1.0,
            (_, true) => 0.5,
            _ => 0.0,
        };
        let followed = f64::from(self.followed);
        // How others reacted per view, evened out while few people have seen the post.
        let rate =
            |count: f64, assumed: f64, high: f64| ((count + assumed) / (self.views + VIEWS_ASSUMED) / high).min(1.0);
        let follow = if self.followed { 0.0 } else { chance(-5.0 + 1.8 * friends + 1.2 * interest + 0.6 * place) };
        let reply = chance(
            -4.0 + 2.2 * close
                + 1.2 * interest
                + 0.8 * friends
                + 0.5 * place
                + 0.6 * followed
                + 1.4 * rate(self.replies, 1.0, 0.08),
        );
        let like = chance(
            -2.6 + 1.8 * close
                + 1.2 * interest
                + 0.6 * friends
                + 0.4 * place
                + 0.5 * followed
                + 1.4 * rate(self.likes, 2.0, 0.2),
        );
        let share = chance(
            -4.2 + 1.2 * close
                + 1.0 * interest
                + 0.8 * friends
                + 0.3 * place
                + 0.4 * followed
                + 1.4 * rate(self.shares, 0.5, 0.04),
        );
        let save = chance(
            -4.0 + 1.0 * close
                + 1.3 * interest
                + 0.4 * friends
                + 0.2 * place
                + 0.2 * followed
                + 1.4 * rate(self.saves, 0.5, 0.06),
        );
        let profile = chance(-3.6 + 0.8 * close + 0.9 * friends + 0.7 * interest + 0.4 * place - 0.6 * followed);
        let time = chance(-1.8 + 1.3 * close + 1.5 * interest + 0.4 * friends + 0.8 * rate(self.replies, 1.0, 0.08));
        let skip = chance(-1.0 - 1.6 * close - 1.2 * interest - 0.5 * followed + 3.5 * hidden);
        let hide = chance(-3.6 - 1.4 * close - 1.4 * interest - 0.5 * followed + 3.5 * hidden);
        let reported = (self.reports / (self.views + VIEWS_ASSUMED) / 0.01).min(1.0);
        let report = chance(-6.5 - 1.5 * close - 0.5 * followed + 2.5 * reported);
        let value = WORTH_REPLY * reply
            + WORTH_LIKE * like
            + WORTH_SHARE * share
            + WORTH_SAVE * save
            + WORTH_FOLLOW * follow
            + WORTH_PROFILE * profile
            + WORTH_TIME * time
            - COST_SKIP * skip
            - COST_HIDE * hide
            - COST_REPORT * report;
        value.max(0.01)
    }

    fn reason(&self, history: &History) -> Reason {
        let replies = history.get(&format!("p{}", self.user_id)).map_or(0.0, |done| done.replies);
        let kind = if replies >= OFTEN_REPLIES {
            Why::Replies
        } else if self.in_my_community {
            Why::Community
        } else if self.followed {
            Why::Following
        } else if self.liked_by_followed > 0 {
            return Reason { kind: Why::Friends, count: self.liked_by_followed };
        } else if self.same_faculty {
            Why::Faculty
        } else if self.popular {
            Why::Popular
        } else {
            Why::New
        };
        Reason { kind, count: 0 }
    }
}

/// Orders the pool. What the student just posted comes first, then the highest score. A post and its
/// repost count as one.
pub fn rank(viewer: i64, pool: Vec<Candidate>, history: &History, now: DateTime<Utc>) -> Vec<Ranked> {
    let mut best: HashMap<i64, (f64, Candidate)> = HashMap::with_capacity(pool.len());
    for post in pool {
        let Some(factor) = SEEN_FACTOR.get(post.seen as usize) else { continue };
        let hours = (now - post.created_at).as_seconds_f64().max(0.0) / 3600.0;
        let score = if post.user_id == viewer {
            f64::INFINITY
        } else {
            post.value(history) / (1.0 + hours / HALF_LIFE) * factor
        };
        let id = post.repost_of.unwrap_or(post.thread_id);
        let better =
            best.get(&id).is_none_or(|(old, other)| score > *old || score == *old && post.thread_id < other.thread_id);
        if better {
            best.insert(id, (score, post));
        }
    }
    let mut list: Vec<(f64, Candidate)> = best.into_values().collect();
    list.sort_by(|(a, one), (b, other)| b.total_cmp(a).then(other.thread_id.cmp(&one.thread_id)));

    let mut ranked: Vec<Ranked> = Vec::with_capacity(list.len().min(MOST_POSTS));
    let mut last_place: HashMap<i64, usize> = HashMap::new();
    while !list.is_empty() && ranked.len() < MOST_POSTS {
        let place = ranked.len();
        let near = |post: &Candidate| last_place.get(&post.user_id).is_some_and(|last| place - last < AUTHOR_GAP);
        let new_voice = |post: &Candidate| {
            post.user_id != viewer
                && post.views < NEW_VOICE_VIEWS
                && now - post.created_at < NEW_VOICE_AGE
                && !near(post)
        };
        let pick = (place == NEW_VOICE_PLACE - 1)
            .then(|| list.iter().position(|(_, post)| new_voice(post)))
            .flatten()
            .or_else(|| list.iter().position(|(_, post)| !near(post)))
            .unwrap_or(0);
        let (_, post) = list.remove(pick);
        last_place.insert(post.user_id, place);
        ranked.push(Ranked { id: post.thread_id, reason: post.reason(history) });
    }
    ranked
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Made by the Go version of this app, which students know. Whoever changes a number above changes the
    /// feed on purpose, and then these answers no longer hold.
    #[derive(Deserialize)]
    struct Answer {
        viewer: i64,
        history: History,
        posts: Vec<Valued>,
        order: Vec<Ranked>,
    }

    #[derive(Deserialize)]
    struct Valued {
        #[serde(flatten)]
        post: Candidate,
        value: f64,
    }

    #[test]
    fn the_same_feed_as_before() {
        let now = "2026-12-25T05:00:00Z".parse().unwrap();
        let answers: Vec<Answer> = serde_json::from_str(include_str!("rank_answers.json")).unwrap();
        for (number, answer) in answers.into_iter().enumerate() {
            for Valued { post, value } in &answer.posts {
                let got = post.value(&answer.history);
                assert!((got - value).abs() < 1e-9, "feed {number}, post {}: {got}, not {value}", post.thread_id);
            }
            let pool = answer.posts.into_iter().map(|valued| valued.post).collect();
            assert_eq!(rank(answer.viewer, pool, &answer.history, now), answer.order, "feed {number}");
        }
    }

    fn post(id: i64, user: i64, hours: i64, now: DateTime<Utc>) -> Candidate {
        Candidate {
            thread_id: id,
            user_id: user,
            repost_of: None,
            topics: String::new(),
            created_at: now - TimeDelta::hours(hours),
            likes: 0.0,
            replies: 0.0,
            shares: 0.0,
            saves: 0.0,
            views: 0.0,
            reports: 0.0,
            liked_by_followed: 0,
            seen: 0,
            followed: false,
            same_faculty: false,
            same_campus: false,
            in_my_community: false,
            popular: false,
        }
    }

    /// The eight sample posts on the page about the algorithm, with their scores and order.
    #[test]
    fn the_example_on_the_about_page() {
        let now = Utc::now();
        let done = |points: f64, replies: f64| Done { points, replies };
        let history: History = [
            ("p1", done(31.0, 6.0)),
            ("p2", done(1.0, 0.0)),
            ("p3", done(11.0, 1.0)),
            ("p7", done(2.0, 0.0)),
            ("p8", done(1.0, 0.0)),
            ("study", done(14.0, 0.0)),
            ("humour", done(3.0, 0.0)),
            ("design", done(11.0, 0.0)),
            ("campus", done(5.0, 0.0)),
            ("market", done(1.0, 0.0)),
        ]
        .into_iter()
        .map(|(key, done)| (key.to_owned(), done))
        .collect();
        // id, person, topic, hours, faculty, campus, followed, liked by, views, likes, replies, shares, saves, reports
        let samples = [
            (1, 1, "study", 3, true, true, true, 2, [120., 14., 9., 1., 3., 0.], 8.149332),
            (2, 2, "humour", 7, false, true, false, 1, [2400., 410., 22., 60., 15., 3.], 0.872263),
            (3, 3, "design", 5, false, true, false, 1, [210., 26., 7., 6., 19., 0.], 3.922786),
            (4, 4, "campus", 1, true, true, false, 0, [12., 1., 2., 0., 0., 0.], 1.549524),
            (5, 1, "study", 2, true, true, true, 0, [60., 5., 1., 0., 0., 0.], 5.898805),
            (6, 6, "gaming", 10, false, false, false, 0, [1500., 190., 41., 22., 8., 0.], 0.005455),
            (7, 7, "study", 6, false, true, false, 4, [340., 52., 31., 4., 6., 0.], 3.547760),
            (8, 8, "market", 20, false, true, true, 0, [180., 3., 2., 0., 2., 0.], 0.366672),
        ];
        let mut pool = Vec::new();
        for (id, user, topic, hours, same_faculty, same_campus, followed, liked_by_followed, counts, score) in samples {
            let [views, likes, replies, shares, saves, reports] = counts;
            let sample = Candidate {
                topics: topic.into(),
                same_faculty,
                same_campus,
                followed,
                liked_by_followed,
                views,
                likes,
                replies,
                shares,
                saves,
                reports,
                ..post(id, user, hours, now)
            };
            let got = sample.value(&history) / (1.0 + hours as f64 / HALF_LIFE);
            assert!((got - score).abs() < 1e-6, "post {id}: {got}, not {score}");
            pool.push(sample);
        }
        let order: Vec<i64> = rank(99, pool, &history, now).into_iter().map(|post| post.id).collect();
        assert_eq!(order, [1, 3, 7, 4, 5, 2, 8, 6]);
    }

    #[test]
    fn nobody_appears_twice_within_three_places() {
        let now = Utc::now();
        // Person 1 has the six best posts. Nine others have the rest.
        let author = |id: i64| if id > 6 { 2 + id % 9 } else { 1 };
        let pool = (1..=30)
            .map(|id| Candidate { replies: (31 - id) as f64, views: 500.0, ..post(id, author(id), 1, now) })
            .collect();
        let order = rank(99, pool, &History::new(), now);
        assert_eq!(order.len(), 30);
        for near in order.windows(4) {
            let mut people: Vec<i64> = near.iter().map(|post| author(post.id)).collect();
            people.sort_unstable();
            people.dedup();
            assert_eq!(people.len(), 4, "{near:?}");
        }
    }
}
