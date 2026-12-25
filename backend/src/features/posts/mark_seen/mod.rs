use crate::{
    app::App,
    platform::{
        error::{Result, invalid},
        http::{Json, Me},
    },
};
use axum::{extract::State, http::StatusCode};
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
pub(super) struct Seen {
    posts: Vec<SeenPost>,
}

#[derive(Serialize, Deserialize)]
struct SeenPost {
    id: i64,
    #[serde(default)]
    seconds: i32,
    #[serde(default)]
    from: String,
}

impl SeenPost {
    /// Corrects what the app sent. Passing a post outside the feeds says nothing about its topic: the reader
    /// was looking for something else.
    fn clean(&mut self) {
        self.seconds = self.seconds.clamp(0, 600);
        match self.from.as_str() {
            "for_you" | "following" | "faculty" => return,
            "profile" | "search" => {}
            _ => self.from = "other".to_owned(),
        }
        self.seconds = self.seconds.max(1);
    }
}

/// Saves which posts were on screen and for how long. A repost counts as the post behind it. The author's
/// own look does not count. [`count_views`] adds the first views to the counters later.
pub(super) async fn mark_seen(State(app): State<App>, me: Me, Json(mut seen): Json<Seen>) -> Result<StatusCode> {
    if seen.posts.is_empty() || seen.posts.len() > 50 {
        return Err(invalid("bad_request", "invalid request body"));
    }
    seen.posts.iter_mut().for_each(SeenPost::clean);
    let mut change = app.write.begin().await?;
    // Does not wait for the disk. A crash can lose the views of the last moment.
    sqlx::query!("SET LOCAL synchronous_commit = off").execute(&mut *change).await?;
    sqlx::query!(
        r#"WITH looked AS (
            SELECT p.thread_id, sum(i.seconds) AS seconds, min(i."from") AS place
            FROM jsonb_to_recordset($2) AS i (id bigint, seconds integer, "from" text)
            JOIN threads t ON t.thread_id = i.id
            JOIN threads p ON p.thread_id = CASE WHEN t.type = 'REPOST' THEN t.original_thread_id ELSE t.thread_id END
            WHERE p.user_id <> $1
            GROUP BY p.thread_id
        ), saved AS (
            INSERT INTO post_seen (user_id, thread_id, seconds)
            SELECT $1, thread_id, LEAST(600, seconds) FROM looked ORDER BY thread_id
            ON CONFLICT (user_id, thread_id) DO UPDATE SET
                times = LEAST(post_seen.times + 1, 100),
                seconds = LEAST(post_seen.seconds + excluded.seconds, 3600),
                seen_at = now()
            RETURNING thread_id, times
        )
        INSERT INTO new_views (thread_id, day, place)
        SELECT thread_id, CAST(now() AT TIME ZONE 'Asia/Jakarta' AS date), place
        FROM saved JOIN looked USING (thread_id) WHERE times = 1"#,
        me.id,
        sqlx::types::Json(&seen.posts) as _
    )
    .execute(&mut *change)
    .await?;
    change.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_the_app_sent_is_corrected() {
        for (seconds, from, clean, place) in [
            (0, "for_you", 0, "for_you"),
            (0, "search", 1, "search"),
            (-5, "elsewhere", 1, "other"),
            (9999, "faculty", 600, "faculty"),
        ] {
            let mut seen = SeenPost { id: 1, seconds, from: from.to_owned() };
            seen.clean();
            assert_eq!((seen.seconds, seen.from.as_str()), (clean, place));
        }
    }
}
