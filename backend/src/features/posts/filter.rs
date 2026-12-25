use super::for_you::rank::MOST_SEEN;
use crate::platform::db::like;
use serde::Serialize;
use sqlx::{Postgres, QueryBuilder};
use std::sync::LazyLock;
use uuid::Uuid;

/// Above this many followed people, walking through the newest posts finds enough of them sooner.
pub(super) const MANY_OWNERS: i64 = 500;

pub(super) const ENGAGEMENT: &str = "threads.like_count + 3 * threads.comment_count + 5 * threads.repost_count \
    + 4 * threads.bookmark_count + 2 * threads.share_count";

pub const NOT_HIDDEN: &str = "NOT EXISTS (SELECT 1 FROM post_hidden h
    WHERE h.user_id = $1 AND h.thread_id IN (threads.thread_id, threads.original_thread_id))";

/// Drops posts marked Not interested and posts already seen three times.
pub static WANTED: LazyLock<String> = LazyLock::new(|| {
    format!(
        "({NOT_HIDDEN} AND NOT EXISTS (SELECT 1 FROM post_seen s WHERE s.user_id = $1 AND s.times >= {MOST_SEEN}
            AND s.thread_id =
                CASE WHEN threads.type = 'REPOST' THEN threads.original_thread_id ELSE threads.thread_id END))"
    )
});

#[derive(Clone, Copy, Default, PartialEq, Serialize)]
pub enum Sort {
    #[default]
    Recent,
    /// Most reactions first.
    Top,
    /// Most likes first.
    Likes,
}

/// Which posts are in a list. What is not set does not matter.
#[derive(Clone, Default, Serialize)]
pub struct Filter {
    pub sort: Sort,
    pub author: Option<i64>,
    /// Part of what people type in Search: `from:name`.
    pub username: Option<String>,
    pub not_author: Option<i64>,
    pub parent: Option<i64>,
    pub quote_of: Option<i64>,
    pub community: Option<i64>,
    pub event: Option<Uuid>,
    pub faculty: Option<i64>,
    /// By people the viewer follows.
    pub following: bool,
    pub my_communities: bool,
    pub liked: bool,
    pub saved: bool,
    pub collection: Option<i64>,
    /// The archive of the viewer.
    pub archived: bool,
    pub kinds: Vec<&'static str>,
    pub has_media: bool,
    pub days: Option<i32>,
    pub words: String,
    /// Posts with one of these words, or by one of these people.
    pub topics: Vec<String>,
    pub or_by: Vec<i64>,
    /// Not hidden, and not seen too often.
    pub wanted: bool,
    pub seen_often: bool,
}

/// Whose posts a list shows, when it follows people or communities.
pub(super) struct Owners {
    pub(super) all: &'static str,
    pub(super) member: &'static str,
    /// The column in threads.
    pub(super) owner: &'static str,
}

const FOLLOWED: Owners =
    Owners { all: "SELECT following_id FROM follows WHERE follower_id = $1", member: "following_id", owner: "user_id" };

const JOINED: Owners = Owners {
    all: "SELECT community_id FROM community_members WHERE user_id = $1",
    member: "community_members.community_id",
    owner: "community_id",
};

impl Filter {
    pub(super) fn owners(&self) -> Option<Owners> {
        if self.following {
            Some(FOLLOWED)
        } else if self.my_communities {
            Some(JOINED)
        } else {
            None
        }
    }

    /// The table whose created_at orders the list.
    pub(super) fn orders(&self) -> &'static str {
        if self.collection.is_some() {
            "item"
        } else if self.liked {
            "likes"
        } else if self.saved {
            "bookmarks"
        } else {
            "threads"
        }
    }

    /// Writes FROM and WHERE, without the owners.
    pub(super) fn write(&self, query: &mut QueryBuilder<Postgres>) {
        query.push(match self.orders() {
            "item" => " FROM threads JOIN bookmark_collection_items item ON item.thread_id = threads.thread_id",
            "likes" => " FROM threads JOIN likes ON likes.thread_id = threads.thread_id AND likes.user_id = $1",
            "bookmarks" => {
                " FROM threads JOIN bookmarks ON bookmarks.thread_id = threads.thread_id AND bookmarks.user_id = $1"
            }
            _ => " FROM threads",
        });
        query.push(" WHERE true");
        if let Some(collection) = self.collection {
            query.push(" AND item.collection_id = ").push_bind(collection);
        }
        // The inner SELECT hides the value. Without it Postgres plans these long rules again each time somebody
        // opens a community, which takes several times longer than reading its posts.
        for (column, value) in [("user_id", self.author), ("parent_id", self.parent), ("community_id", self.community)]
        {
            if let Some(value) = value {
                query.push(format!(" AND threads.{column} = (SELECT ")).push_bind(value).push(")");
            }
        }
        if self.archived {
            query.push(" AND threads.user_id = $1 AND threads.type = 'POST' AND threads.archived_at <= now()");
        }
        if let Some(username) = &self.username {
            query
                .push(" AND threads.user_id IN (SELECT user_id FROM users WHERE lower(user_name) = lower(")
                .push_bind(username.clone())
                .push("))");
        }
        if let Some(days) = self.days {
            query.push(" AND threads.created_at > now() - make_interval(days => ").push_bind(days).push(")");
        }
        if let Some(other) = self.not_author {
            query.push(" AND threads.user_id <> ").push_bind(other);
        }
        if let Some(quoted) = self.quote_of {
            query.push(" AND threads.type <> 'REPOST' AND threads.original_thread_id = ").push_bind(quoted);
        }
        if let Some(faculty) = self.faculty {
            query
                .push(" AND threads.user_id IN (SELECT user_id FROM users WHERE faculty_id = ")
                .push_bind(faculty)
                .push(")");
        }
        if let Some(event) = self.event {
            // Posts of the event, plus replies to them and reposts of them.
            query.push(" AND threads.thread_id IN (WITH tagged AS (SELECT thread_id FROM threads WHERE event_id = ");
            query.push_bind(event).push(
                ") SELECT thread_id FROM tagged
                UNION SELECT t.thread_id FROM threads t JOIN tagged ON t.root_id = tagged.thread_id
                UNION SELECT t.thread_id FROM threads t
                    JOIN tagged ON t.original_thread_id = tagged.thread_id AND t.type = 'REPOST')",
            );
        }
        if self.has_media {
            query.push(" AND EXISTS (SELECT 1 FROM thread_media m WHERE m.thread_id = threads.thread_id)");
        }
        if self.wanted {
            query.push(" AND ").push(WANTED.as_str());
        }
        if self.seen_often {
            query.push(format!(
                " AND {NOT_HIDDEN} AND threads.thread_id IN
                    (SELECT thread_id FROM post_seen WHERE user_id = $1 AND times >= {MOST_SEEN})"
            ));
        }
        if !self.kinds.is_empty() {
            query.push(" AND threads.type = ANY(").push_bind(self.kinds.clone()).push(")");
        }
        if !self.topics.is_empty() || !self.or_by.is_empty() {
            query.push(" AND (threads.user_id = ANY(").push_bind(self.or_by.clone()).push(")");
            if !self.topics.is_empty() {
                query.push(" OR threads.type <> 'REPOST' AND threads.content ~* ").push_bind(whole_words(&self.topics));
            }
            query.push(")");
        }
        if !self.words.is_empty() {
            query.push(" AND threads.type <> 'REPOST' AND threads.content ILIKE ").push_bind(like(&self.words));
        }
    }

    /// A search reads other posts for every word, so a saved plan for the last word is no use.
    pub(super) fn is_search(&self) -> bool {
        !self.words.is_empty() || !self.topics.is_empty()
    }
}

/// Matches whole words, so the topic "lab" does not find "label".
fn whole_words(words: &[String]) -> String {
    // A space or an ASCII sign. The text index works only with a short list like this one: with "anything but
    // a letter" a rare word reads every post. So a word beside an emoji is not found.
    const AROUND: &str = r#"[ \n\t\r#(.,?!:;)"'/@*+=~&%$<>{}|`^\\\-\[\]]"#;
    let words: Vec<String> = words.iter().map(|word| regex::escape(word)).collect();
    format!("(^|{AROUND})({})($|{AROUND})", words.join("|"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn topics_match_whole_words() {
        // Postgres reads this pattern, and the parts used here mean the same in Rust.
        let pattern = regex::RegexBuilder::new(&whole_words(&["lab".into(), "c++".into()]))
            .case_insensitive(true)
            .build()
            .unwrap();
        for (text, found) in
            [("Lab today", true), ("the #lab", true), ("label", false), ("I like C++!", true), ("collab", false)]
        {
            assert_eq!(pattern.is_match(text), found, "{text}");
        }
    }
}
