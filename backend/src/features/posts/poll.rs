use crate::platform::{
    error::{Result, invalid},
    files::check_image,
    http::{Form, Upload},
    text,
};
use chrono::{DateTime, TimeDelta, Utc};
use sqlx::PgConnection;

pub struct NewPoll {
    question: String,
    ends_at: DateTime<Utc>,
    labels: Vec<String>,
    pub(super) images: Vec<Upload>,
}

pub(super) const POLL_FIELDS: [&str; 3] = ["poll_question", "poll_options", "poll_duration_seconds"];

/// None when the form has no poll.
pub(super) fn read_poll(form: &Form) -> Result<Option<NewPoll>> {
    let question = form.text("poll_question").trim().to_owned();
    let labels: Vec<String> = form.texts("poll_options").iter().map(|label| label.trim().to_owned()).collect();
    let lasts = form.text("poll_duration_seconds").trim();
    if question.is_empty() && labels.is_empty() && lasts.is_empty() {
        return Ok(None);
    }
    let wrong = |message: &str| invalid("bad_poll", message);
    let Ok(lasts) = lasts.parse::<i64>() else {
        return Err(wrong("poll_duration_seconds is required and must be an integer"));
    };
    if text::length(&question) > 280 {
        return Err(wrong("poll question must be 280 characters or less"));
    }
    match labels.len() {
        0 | 1 => return Err(wrong("poll must have at least 2 options")),
        2..=4 => {}
        _ => return Err(wrong("poll can have at most 4 options")),
    }
    for label in &labels {
        match text::length(label) {
            0 => return Err(wrong("poll option label is required")),
            1..=25 => {}
            _ => return Err(wrong("poll option label must be 25 characters or less")),
        }
    }
    if lasts < 300 {
        return Err(wrong("poll duration must be at least 300 seconds"));
    }
    if lasts > 604_800 {
        return Err(wrong("poll duration must be at most 604800 seconds"));
    }
    let images = form.files("poll_option_images");
    if !images.is_empty() && images.len() != labels.len() {
        return Err(wrong("poll option images must align with labels"));
    }
    images.iter().try_for_each(check_image)?;
    Ok(Some(NewPoll { question, ends_at: Utc::now() + TimeDelta::seconds(lasts), labels, images }))
}

pub(super) async fn save_poll(change: &mut PgConnection, post: i64, poll: &NewPoll, images: &[String]) -> Result<()> {
    let id = sqlx::query_scalar!(
        "INSERT INTO thread_polls (thread_id, question, ends_at) VALUES ($1, $2, $3) RETURNING poll_id",
        post,
        poll.question,
        poll.ends_at
    )
    .fetch_one(&mut *change)
    .await?;
    sqlx::query!(
        "INSERT INTO thread_poll_options (poll_id, label, object_name, position)
        SELECT $1, option.label, COALESCE(option.image, ''), option.place - 1
        FROM unnest($2::text[], $3::text[]) WITH ORDINALITY AS option (label, image, place)",
        id,
        &poll.labels,
        images
    )
    .execute(change)
    .await?;
    Ok(())
}
