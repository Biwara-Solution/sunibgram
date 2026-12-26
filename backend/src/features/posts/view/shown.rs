use crate::features::{people::show_profile::Faculty, posts::for_you::rank::Reason};
use serde::Serialize;
use uuid::Uuid;

#[derive(Default, Serialize)]
pub struct Author {
    pub(in crate::features::posts) id: i64,
    pub(in crate::features::posts) name: String,
    pub(in crate::features::posts) username: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub(in crate::features::posts) avatar_url: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(in crate::features::posts) faculty: Option<Faculty>,
}

#[derive(Default, Serialize)]
pub struct Stats {
    pub(in crate::features::posts) likes: i32,
    pub(in crate::features::posts) reposts: i32,
    pub(in crate::features::posts) bookmarks: i32,
    pub(super) comments: i32,
    pub(super) shares: i32,
}

#[derive(Serialize)]
pub(in crate::features::posts) struct Community {
    pub(in crate::features::posts) id: i64,
    pub(in crate::features::posts) name: String,
}

#[derive(Serialize)]
pub struct MediaView {
    pub(in crate::features::posts) media_id: i64,
    pub(in crate::features::posts) url: String,
    #[serde(skip_serializing_if = "is_zero")]
    pub(in crate::features::posts) width: i32,
    #[serde(skip_serializing_if = "is_zero")]
    pub(super) height: i32,
}

fn is_zero(number: &i32) -> bool {
    *number == 0
}

fn is_false(flag: &bool) -> bool {
    !flag
}

#[derive(Serialize)]
pub(in crate::features::posts) struct PollView {
    pub(in crate::features::posts) poll_id: i64,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub(in crate::features::posts) question: String,
    pub(in crate::features::posts) ends_at: String,
    pub(in crate::features::posts) total_votes: i32,
    pub(in crate::features::posts) expired: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(in crate::features::posts) user_voted_option_id: Option<i64>,
    pub(in crate::features::posts) options: Vec<OptionView>,
}

#[derive(Serialize)]
pub(in crate::features::posts) struct OptionView {
    pub(in crate::features::posts) option_id: i64,
    pub(in crate::features::posts) label: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub(in crate::features::posts) image_url: String,
    pub(in crate::features::posts) vote_count: i32,
    pub(in crate::features::posts) percent: f64,
}

/// What every post shows, alone or inside another one.
#[derive(Serialize)]
pub(in crate::features::posts) struct Shown {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(in crate::features::posts) parent_id: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(in crate::features::posts) root_id: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(in crate::features::posts) event_id: Option<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(in crate::features::posts) event_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(in crate::features::posts) community: Option<Community>,
    pub(in crate::features::posts) author: Author,
    pub(in crate::features::posts) content: String,
    pub(in crate::features::posts) reply_permission: String,
    pub(in crate::features::posts) media: Vec<MediaView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(in crate::features::posts) poll: Option<PollView>,
    pub(in crate::features::posts) stats: Stats,
    pub(in crate::features::posts) created_at: String,
    pub(in crate::features::posts) updated_at: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(in crate::features::posts) quote: Option<Quote>,
}

/// The post that a reply answers, or that a quote shows.
#[derive(Serialize)]
pub struct Inner {
    pub(in crate::features::posts) id: i64,
    #[serde(flatten)]
    pub(in crate::features::posts) shown: Shown,
}

/// Without `post` it cannot be shown: the viewer may not see it, or its author deleted it.
#[derive(Serialize)]
pub(in crate::features::posts) struct Quote {
    pub(in crate::features::posts) id: i64,
    #[serde(skip_serializing_if = "is_false")]
    pub(in crate::features::posts) deleted: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(in crate::features::posts) post: Option<Box<Inner>>,
}

#[derive(Serialize)]
pub struct Item {
    #[serde(rename = "type")]
    pub(in crate::features::posts) kind: String,
    pub id: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(in crate::features::posts) parent_context: Option<Inner>,
    #[serde(flatten)]
    pub(in crate::features::posts) shown: Shown,
    pub(super) time_ago: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) action_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) reason: Option<Reason>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) reposted_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) reposted_by_id: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) reposted_by_username: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) reposted_by_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) original_thread_id: Option<i64>,
    pub(super) is_liked: bool,
    pub(super) is_bookmarked: bool,
    pub(super) is_reposted: bool,
    #[serde(skip_serializing_if = "is_false")]
    pub is_pin: bool,
    pub(super) is_following: bool,
    #[serde(skip_serializing_if = "is_false")]
    pub(super) cannot_reply: bool,
    /// Set while a 24-hour post is up. Its stats are 0 for everyone but the author.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) ends_at: Option<String>,
    /// Only in the archive: author, age or day (a 24-hour post).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) archive_rule: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pinned_by_admin: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pinned_by_event_admin: Option<bool>,
}

#[derive(Default, Serialize)]
pub struct Meta {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_cursor: Option<String>,
    /// The newest post when the first page of For you was made. The app asks what came after it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_id: Option<i64>,
}

#[derive(Serialize)]
pub struct Answer<T = Item> {
    pub data: Vec<T>,
    pub meta: Meta,
}

#[derive(Serialize)]
pub struct MediaItem {
    pub(in crate::features::posts) thread_id: i64,
    pub(in crate::features::posts) media: Vec<MediaView>,
}
