use crate::{
    features::gifs::address::check_gif,
    platform::{
        error::{Error, Result, invalid},
        files::check_size,
        http::{Form, Upload},
        photos, text,
    },
};
use axum::http::StatusCode;
use serde::Deserialize;
use sqlx::PgConnection;

pub const CONTENT_MOST: usize = 500;

const MEDIA_MOST: usize = 4;

pub(super) const EVERYONE: &str = "EVERYONE";

pub(super) fn check_content(content: &str) -> Result<()> {
    if text::length(content) > CONTENT_MOST {
        return Err(invalid("content_too_long", format!("content must be {CONTENT_MOST} characters or less")));
    }
    Ok(())
}

pub(super) fn check_media_count(count: usize) -> Result<()> {
    if count > MEDIA_MOST {
        return Err(Error::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "too_many_files",
            format!("thread can have at most {MEDIA_MOST} media items"),
        ));
    }
    Ok(())
}

pub(super) fn check_media(file: &Upload) -> Result<()> {
    let extension = file.extension();
    let known = [".jpg", ".jpeg", ".png", ".webp", ".gif", ".mp4", ".mov"];
    if !known.contains(&extension.as_str()) {
        return Err(invalid("file_type", format!("unsupported file type: {}", file.name)));
    }
    check_size(file, 5)?;
    match photos::kind(&file.data)? {
        "image/jpeg" | "image/png" | "image/webp" | "image/gif" | "video/mp4" | "video/quicktime"
        | "video/x-msvideo" => Ok(()),
        kind => Err(invalid("file_type", format!("media content type {kind} is not allowed"))),
    }
}

/// A GIF of KLIPY that was chosen for a post. Only its address is kept.
#[derive(Deserialize)]
pub(super) struct Gif {
    url: String,
    /// The app reserves the space with these. A wrong size only looks odd.
    width: u16,
    height: u16,
    /// Where it stands between the new files.
    place: usize,
}

pub(super) fn read_gifs(form: &Form) -> Result<Vec<Gif>> {
    let gifs: Vec<Gif> = match form.text("gifs").trim() {
        "" => Vec::new(),
        gifs => serde_json::from_str(gifs).map_err(|_| invalid("bad_request", "invalid gifs"))?,
    };
    gifs.iter().try_for_each(|gif| check_gif(&gif.url))?;
    Ok(gifs)
}

pub(super) fn check_reply_permission(permission: &str) -> Result<()> {
    if matches!(permission, EVERYONE | "FOLLOWING" | "MUTUAL") {
        return Ok(());
    }
    Err(invalid("bad_request", "invalid reply_permission"))
}

pub(super) async fn save_media(
    change: &mut PgConnection,
    post: i64,
    files: &[Upload],
    names: &[String],
    gifs: &[Gif],
) -> Result<()> {
    let mut rows: Vec<(&str, &str, i32, i32)> = files
        .iter()
        .zip(names)
        .map(|(file, name)| {
            let (width, height) = photos::size(&file.data);
            (name.as_str(), "", width, height)
        })
        .collect();
    for gif in gifs {
        rows.insert(gif.place.min(rows.len()), ("", &gif.url, gif.width.into(), gif.height.into()));
    }
    let names: Vec<String> = rows.iter().map(|row| row.0.into()).collect();
    let gifs: Vec<String> = rows.iter().map(|row| row.1.into()).collect();
    let (widths, heights): (Vec<i32>, Vec<i32>) = rows.iter().map(|row| (row.2, row.3)).unzip();
    sqlx::query!(
        "INSERT INTO thread_media (thread_id, object_name, gif_url, width, height)
        SELECT $1, file.name, file.gif, file.width, file.height
        FROM unnest($2::text[], $3::text[], $4::integer[], $5::integer[])
            WITH ORDINALITY AS file (name, gif, width, height, place)
        ORDER BY place",
        post,
        &names,
        &gifs,
        &widths,
        &heights
    )
    .execute(change)
    .await?;
    Ok(())
}

pub(super) async fn save_hashtags(change: &mut PgConnection, post: i64, content: &str) -> Result<()> {
    let names = text::hashtags(content);
    if names.is_empty() {
        return Ok(());
    }
    // The names are in order, so two posts with the same new hashtags never wait for each other.
    sqlx::query!("INSERT INTO hashtags (name) SELECT unnest($1::text[]) ON CONFLICT DO NOTHING", &names)
        .execute(&mut *change)
        .await?;
    sqlx::query!(
        "INSERT INTO thread_hashtags (thread_id, hashtag_id) SELECT $1, id FROM hashtags WHERE name = ANY($2)
        ON CONFLICT DO NOTHING",
        post,
        &names as &[String]
    )
    .execute(change)
    .await?;
    Ok(())
}
