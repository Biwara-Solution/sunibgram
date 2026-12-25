use super::{
    crypto,
    message::{check_text, message_not_found, sent},
    room::room_changed,
    seat::{seat, tell},
    view::{answers, stored},
};
use crate::{
    app::App,
    platform::{
        error::{Error, Result, invalid},
        files::{Place, check_size},
        http::{Form, Me, Path, Upload},
        photos, text,
    },
};
use axum::{Json, extract::State, http::StatusCode};
use serde_json::{Value, json};

const FILES_MOST: usize = 4;

const FILE_MB: usize = 20;

const GIF_MOST: usize = 2000;

/// Only GIFs from Klipy. Every reader's app loads this address, so nothing that a browser could read as
/// another server gets through.
fn check_gif(url: &str) -> Result<()> {
    let wrong = |message: &str| invalid("bad_gif", message);
    if text::length(url) > GIF_MOST {
        return Err(wrong("gifURL must be 2000 characters or less"));
    }
    let rest = url.strip_prefix("https://").filter(|_| !url.contains(|c: char| c.is_whitespace() || c.is_control()));
    let host = rest.and_then(|rest| rest.split(['/', '?', '#']).next()).filter(|host| {
        !host.is_empty() && host.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | ':'))
    });
    let Some(host) = host else { return Err(wrong("gif_url must be a valid HTTPS URL")) };
    let host = host.split(':').next().unwrap_or_default().to_ascii_lowercase();
    if host == "klipy.com" || host.ends_with(".klipy.com") {
        return Ok(());
    }
    Err(wrong("gif_url must be from Klipy"))
}

/// The type of a file, by its first bytes. A voice note starts like a video, so its name, and for WebM
/// the codecs inside, tell which of the two it is.
fn media_type(file: &Upload) -> Result<String> {
    let extension = file.extension();
    let known =
        [".jpg", ".jpeg", ".png", ".gif", ".webp", ".mp4", ".mov", ".mkv", ".webm", ".ogg", ".mp3", ".m4a", ".wav"];
    if !known.contains(&extension.as_str()) {
        return Err(invalid("file_type", "only image, video, and audio files are allowed"));
    }
    check_size(file, FILE_MB)?;
    let kind = photos::kind(&file.data)?;
    let sound = match extension.as_str() {
        ".ogg" | ".mp3" | ".m4a" | ".wav" => true,
        ".webm" => {
            let head = &file.data[..file.data.len().min(4096)];
            ![&b"V_VP"[..], b"V_AV1", b"V_MPEG"].iter().any(|codec| head.windows(codec.len()).any(|at| at == *codec))
        }
        _ => false,
    };
    match kind.split_once('/') {
        Some(("video", rest)) if sound => Ok(format!("audio/{rest}")),
        Some(("image" | "video" | "audio", _)) => Ok(kind.to_owned()),
        _ => Err(invalid("file_type", format!("media content type {kind} is not allowed"))),
    }
}

pub(super) async fn send(
    State(app): State<App>,
    me: Me,
    Path(room): Path<i64>,
    form: Form,
) -> Result<(StatusCode, Json<Value>)> {
    let message = check_text(form.text("message"))?;
    let gif = Some(form.text("gif_url").trim()).filter(|gif| !gif.is_empty());
    gif.map(check_gif).transpose()?;
    let reply_to = form.text("reply_to_id").trim().parse::<i64>().ok().filter(|id| *id > 0);
    let files = form.files("files");
    if message.is_empty() && gif.is_none() && files.is_empty() {
        return Err(invalid("message_empty", "message or media is required"));
    }
    if files.len() > FILES_MOST {
        return Err(invalid("too_many_files", format!("maximum {FILES_MOST} media files allowed per message")));
    }
    let types = files.iter().map(media_type).collect::<Result<Vec<_>>>()?;
    let seat = seat(&app, me.id, room).await?;
    seat.may_write()?;
    if let Some(reply_to) = reply_to {
        // A message of another room would hand its words to people who are not in it.
        sqlx::query_scalar!(
            "SELECT chat_id FROM chats WHERE chat_id = $1 AND room_id = $2 AND deleted_at IS NULL",
            reply_to,
            room
        )
        .fetch_optional(&app.write)
        .await?
        .ok_or_else(message_not_found)?;
    }
    let sealed = if message.is_empty() { None } else { Some(crypto::seal(&seat.key, message.as_bytes())?) };

    let names = app.files.store_all(Place::Chat, &files).await?;
    let sizes: Vec<i64> = files.iter().map(|file| file.data.len() as i64).collect();
    let saving = async {
        // Asked again, because storing the files can take minutes.
        if !names.is_empty() {
            super::seat::seat(&app, me.id, room).await?.may_write()?;
        }
        let mut change = app.write.begin().await?;
        let chat = sqlx::query_scalar!(
            "INSERT INTO chats (room_id, sender_id, reply_to_id, message, gif_url) VALUES ($1, $2, $3, $4, $5)
            RETURNING chat_id",
            room,
            me.id,
            reply_to,
            sealed,
            gif
        )
        .fetch_one(&mut *change)
        .await?;
        sqlx::query!(
            "INSERT INTO chat_media (chat_id, object_name, media_type, file_size)
            SELECT $1, file.name, file.kind, file.size
            FROM unnest($2::text[], $3::text[], $4::bigint[]) WITH ORDINALITY AS file (name, kind, size, place)
            ORDER BY place",
            chat,
            &names,
            &types,
            &sizes
        )
        .execute(&mut *change)
        .await?;
        sent(&mut change, me.id, &[room], &[chat]).await?;
        change.commit().await?;
        Ok::<i64, Error>(chat)
    };
    let chat = match saving.await {
        Ok(chat) => chat,
        Err(error) => {
            app.files.drop(&names).await;
            return Err(error);
        }
    };
    let read = async {
        let rows = stored(&app.write, room, chat + 1, 1).await?;
        let message = answers(&app, me.id, &seat.key, rows).await?.pop().ok_or_else(message_not_found)?;
        Ok::<Value, Error>(serde_json::to_value(message)?)
    };
    let message = match read.await {
        Ok(message) => {
            tell(&app, room, "message:new", message.clone()).await;
            message
        }
        // The message is saved. An error now would make the person send it again.
        Err(_) => {
            room_changed(&app, room).await;
            json!({ "chat_id": chat, "room_id": room })
        }
    };
    Ok((StatusCode::CREATED, Json(json!({ "data": message }))))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_gif_comes_from_klipy_only() {
        for url in ["https://klipy.com/a.gif", "https://Static.KLIPY.com:443/a.gif?x=1"] {
            assert!(check_gif(url).is_ok(), "{url}");
        }
        for url in [
            "http://klipy.com/a.gif",
            "https://evil.com/klipy.com",
            "https://evilklipy.com/a.gif",
            "https://klipy.com.evil.com/a.gif",
            "https://evil.com\\.klipy.com/a.gif",
            "https://evil.com\\@media.klipy.com/a.gif",
            "https://klipy.com@evil.com/a.gif",
            "https://evil.com#.klipy.com",
            "https://",
        ] {
            assert!(check_gif(url).is_err(), "{url}");
        }
    }

    #[test]
    fn a_voice_note_is_not_a_video() {
        let file = |name: &str, data: &[u8]| Upload { name: name.into(), data: data.to_vec().into() };
        let sound = b"\x1a\x45\xdf\xa3 A_OPUS";
        let film = b"\x1a\x45\xdf\xa3 V_VP8 A_OPUS";
        assert_eq!(media_type(&file("voice-note.webm", sound)).unwrap(), "audio/webm");
        assert_eq!(media_type(&file("film.webm", film)).unwrap(), "video/webm");
        assert_eq!(media_type(&file("voice-note.m4a", b"\0\0\0\x18ftypisom")).unwrap(), "audio/mp4");
        assert_eq!(media_type(&file("film.mp4", b"\0\0\0\x18ftypisom")).unwrap(), "video/mp4");
        assert_eq!(media_type(&file("photo.webm", b"\xff\xd8\xff photo")).unwrap(), "image/jpeg");
        assert!(media_type(&file("note.ogg", b"<script>")).is_err());
        assert!(media_type(&file("page.html", sound)).is_err());
    }
}
