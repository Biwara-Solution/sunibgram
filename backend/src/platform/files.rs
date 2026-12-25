//! Photos, videos and documents. They are on Tencent COS, or on SeaweedFS in development: both speak
//! S3. There are two buckets: everyone can read "media", and "private" needs a link that ends.

use std::time::{Duration, SystemTime};

use aws_sdk_s3::{
    Client, Config,
    config::{BehaviorVersion, Credentials, Region, RequestChecksumCalculation, ResponseChecksumValidation},
    presigning::PresigningConfig,
    primitives::ByteStream,
};
use bytes::Bytes;
use futures_util::{
    StreamExt,
    future::{join_all, try_join_all},
    stream,
};
use sqlx::PgPool;
use tokio::time::timeout;
use uuid::Uuid;

use super::{
    config::Storage,
    error::{Result, internal, invalid},
    http::Upload,
    photos,
};
use crate::app::App;

// A call that hangs must not keep a request or a timed job busy for ever.
const UPLOAD_TIME: Duration = Duration::from_secs(120);
const DELETE_TIME: Duration = Duration::from_secs(15);
/// The name of a file never changes, so a browser can keep it. Not longer than a week, so a deleted
/// photo does not stay in a CDN for long.
const KEEP: &str = "max-age=604800, immutable";
const LINK_LASTS: Duration = Duration::from_secs(24 * 60 * 60);

pub const MB: usize = 1024 * 1024;

/// What a file is for. It decides the folder, who can read it and which small copies there are.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Place {
    Avatar,
    Post,
    Poll,
    CommunityBanner,
    CommunityEventBanner,
    EventBanner,
    GroupAvatar,
    Feedback,
    Chat,
    EventDocument,
}

impl Place {
    fn folder(self) -> &'static str {
        match self {
            Self::Avatar => "avatar",
            Self::Post | Self::Feedback => "post",
            Self::Poll => "poll",
            Self::CommunityBanner => "community-banner",
            Self::CommunityEventBanner => "community-event-banner",
            Self::EventBanner => "event-banner",
            Self::GroupAvatar => "group-avatar",
            Self::Chat => "chat",
            Self::EventDocument => "document-event",
        }
    }

    /// Widths of the copies that the lists load instead of the full photo. The name of the photo says
    /// which copies exist: "post/<id>-w320-640.jpg" has "post/<id>-w320-640_320.jpg" and "..._640.jpg".
    /// The website reads the same names, in lib/photo.ts.
    fn copies(self) -> &'static [u32] {
        match self {
            Self::Avatar | Self::GroupAvatar | Self::Poll => &[128, 320],
            Self::Post | Self::Feedback => &[320, 640, 1080],
            Self::Chat => &[640],
            Self::CommunityBanner | Self::CommunityEventBanner | Self::EventBanner => &[640, 1080],
            Self::EventDocument => &[],
        }
    }
}

#[derive(Clone)]
pub struct Files {
    client: Client,
    media: String,
    private: String,
    public_url: String,
    /// For names of files that could not be deleted.
    db: PgPool,
}

impl Files {
    pub fn new(config: &Storage, db: PgPool) -> Self {
        let endpoint = config.endpoint.clone().unwrap_or_else(|| format!("https://cos.{}.myqcloud.com", config.region));
        let client = Client::from_conf(
            Config::builder()
                .behavior_version(BehaviorVersion::latest())
                .region(Region::new(config.region.clone()))
                .endpoint_url(endpoint)
                // Tencent has one address for each bucket, SeaweedFS one for all.
                .force_path_style(config.endpoint.is_some())
                .credentials_provider(Credentials::new(&config.key_id, &config.key, None, None, "settings"))
                // Tencent refuses the checksums that the library adds by default.
                .request_checksum_calculation(RequestChecksumCalculation::WhenRequired)
                .response_checksum_validation(ResponseChecksumValidation::WhenRequired)
                .build(),
        );
        Self {
            client,
            media: config.media_bucket.clone(),
            private: config.private_bucket.clone(),
            public_url: config.public_url.clone(),
            db,
        }
    }

    fn bucket(&self, name: &str) -> &str {
        match name.split('/').next() {
            Some("chat" | "document-event") => &self.private,
            _ => &self.media,
        }
    }

    /// The address of a public file. Empty for no file.
    pub fn url(&self, name: &str) -> String {
        if name.is_empty() { String::new() } else { format!("{}/{name}", self.public_url) }
    }

    /// The same for the smallest copy, for a small round photo.
    pub fn small_url(&self, name: &str) -> String {
        self.url(copy_names(name).first().map_or(name, String::as_str))
    }

    /// Where a file can be opened now, public or private.
    pub async fn address(&self, name: &str) -> Result<String> {
        if self.bucket(name) == self.private { self.link(name).await } else { Ok(self.url(name)) }
    }

    /// A link to a private file. Everyone gets the same one for half a day, so a browser finds a photo
    /// again that it has already.
    pub async fn link(&self, name: &str) -> Result<String> {
        let half_day = LINK_LASTS.as_secs() / 2;
        let now = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map_err(internal)?.as_secs();
        let start = SystemTime::UNIX_EPOCH + Duration::from_secs(now / half_day * half_day);
        let lasts = PresigningConfig::builder().start_time(start).expires_in(LINK_LASTS).build().map_err(internal)?;
        let link = self.client.get_object().bucket(self.bucket(name)).key(name).presigned(lasts).await;
        Ok(link.map_err(|error| internal(format!("no link to a file: {error:?}")))?.uri().to_owned())
    }

    /// Stores a photo after checking that it is one. Returns its name.
    pub async fn store_image(&self, place: Place, file: &Upload) -> Result<String> {
        check_image(file)?;
        self.store(place, file).await
    }

    /// Stores a file that was checked already, with its copies. Returns its name.
    pub async fn store(&self, place: Place, file: &Upload) -> Result<String> {
        let extension = file.extension();
        let copies = photos::copies(file.data.clone(), place.copies()).await?;
        let mark: String = copies.iter().map(|(width, _)| format!("-{width}")).collect();
        let mark = mark.strip_prefix('-').map(|widths| format!("-w{widths}")).unwrap_or_default();
        let name = format!("{}/{}{mark}{extension}", place.folder(), Uuid::new_v4());
        let data = match extension.as_str() {
            ".mp4" | ".mov" => photos::without_place(file.data.clone()),
            _ => file.data.clone(),
        };
        let mut parts = vec![(name.clone(), data, content_type(&extension))];
        parts
            .extend(copies.into_iter().map(|(width, jpeg)| (copy_name(&name, &width.to_string()), jpeg, "image/jpeg")));
        let sent = try_join_all(parts.into_iter().map(|(name, data, kind)| self.put(name, data, kind))).await;
        if let Err(error) = sent {
            self.drop(&[name]).await;
            return Err(error);
        }
        Ok(name)
    }

    /// Stores several files at once: all of them, or none.
    pub async fn store_all(&self, place: Place, files: &[Upload]) -> Result<Vec<String>> {
        let stored = join_all(files.iter().map(|file| self.store(place, file))).await;
        if stored.iter().all(Result::is_ok) {
            return stored.into_iter().collect();
        }
        let (names, errors): (Vec<_>, Vec<_>) = stored.into_iter().partition(Result::is_ok);
        self.drop(&names.into_iter().flatten().collect::<Vec<_>>()).await;
        Err(errors.into_iter().find_map(Result::err).expect("one of them failed"))
    }

    /// Deletes files that nothing in the database names, after the change that needed them failed. One that
    /// cannot be deleted now is left to the job.
    pub async fn drop(&self, names: &[String]) {
        for (name, result) in names.iter().zip(join_all(names.iter().map(|name| self.delete(name))).await) {
            if result.is_err() {
                let noted =
                    sqlx::query!("INSERT INTO deleted_files (object_name) VALUES ($1) ON CONFLICT DO NOTHING", name);
                if let Err(error) = noted.execute(&self.db).await {
                    tracing::error!("a file stays in storage that nothing uses: {name}: {error}");
                }
            }
        }
    }

    async fn put(&self, name: String, data: Bytes, kind: &str) -> Result<()> {
        let sending = self
            .client
            .put_object()
            .bucket(self.bucket(&name))
            .key(&name)
            .content_type(kind)
            .cache_control(KEEP)
            .body(ByteStream::from(data))
            .send();
        match timeout(UPLOAD_TIME, sending).await {
            Ok(Ok(_)) => Ok(()),
            Ok(Err(error)) => Err(internal(format!("file not stored: {error:?}"))),
            Err(_) => Err(internal("file not stored in time")),
        }
    }

    /// Deletes a file and its copies. A file that is gone already is fine.
    pub async fn delete(&self, name: &str) -> Result<()> {
        let mut names = copy_names(name);
        names.push(name.to_owned());
        try_join_all(names.iter().map(async |name| {
            let deleting = self.client.delete_object().bucket(self.bucket(name)).key(name).send();
            match timeout(DELETE_TIME, deleting).await {
                Ok(Ok(_)) => Ok(()),
                Ok(Err(error)) => Err(internal(format!("file not deleted: {error:?}"))),
                Err(_) => Err(internal("file not deleted in time")),
            }
        }))
        .await?;
        Ok(())
    }
}

/// Deletes the files that the database noted when it deleted their rows. A file that cannot be deleted now
/// waits behind the others, so it does not hold them up. After a day the job counts as failed, and `/health`
/// tells it: the Privacy page promises that these files go.
pub async fn delete_waiting(app: App) -> Result<()> {
    let waiting = sqlx::query_scalar!("SELECT object_name FROM deleted_files ORDER BY tries, created_at LIMIT 500")
        .fetch_all(&app.write)
        .await?;
    let tried: Vec<(String, bool)> = stream::iter(waiting)
        .map(|name| {
            let files = app.files.clone();
            async move {
                let gone = files.delete(&name).await.is_ok();
                (name, gone)
            }
        })
        .buffer_unordered(4)
        .collect()
        .await;
    let (gone, stay): (Vec<_>, Vec<_>) = tried.into_iter().partition(|(_, gone)| *gone);
    let names = |files: Vec<(String, bool)>| files.into_iter().map(|(name, _)| name).collect::<Vec<_>>();
    sqlx::query!("DELETE FROM deleted_files WHERE object_name = ANY($1)", &names(gone)).execute(&app.write).await?;
    sqlx::query!("UPDATE deleted_files SET tries = tries + 1 WHERE object_name = ANY($1)", &names(stay))
        .execute(&app.write)
        .await?;
    let stuck = sqlx::query_scalar!(
        r#"SELECT count(*) AS "stuck!" FROM deleted_files WHERE tries > 0 AND created_at < now() - interval '1 day'"#
    )
    .fetch_one(&app.write)
    .await?;
    if stuck > 0 {
        return Err(internal(format!("{stuck} files could not be deleted for more than a day")));
    }
    Ok(())
}

/// Refuses what is not a photo, or is too large.
pub fn check_image(file: &Upload) -> Result<()> {
    if !matches!(file.extension().as_str(), ".jpg" | ".jpeg" | ".png" | ".webp") {
        return Err(invalid("image_type", "image must be jpg, jpeg, png, or webp"));
    }
    check_size(file, 5)?;
    match photos::kind(&file.data)? {
        "image/jpeg" | "image/png" | "image/webp" => Ok(()),
        _ => Err(invalid("image_type", "image must be jpg, jpeg, png, or webp")),
    }
}

pub fn check_size(file: &Upload, most_mb: usize) -> Result<()> {
    if file.data.len() > most_mb * MB {
        return Err(invalid("file_too_large", format!("file must be {most_mb} MB or less")));
    }
    Ok(())
}

/// What the browser is told a file is. What the sender wrote is not used: a page stored as "text/html"
/// would run on the address of the photos.
fn content_type(extension: &str) -> &'static str {
    match extension {
        ".jpg" | ".jpeg" => "image/jpeg",
        ".png" => "image/png",
        ".webp" => "image/webp",
        ".gif" => "image/gif",
        ".mp4" => "video/mp4",
        ".mov" => "video/quicktime",
        ".avi" => "video/x-msvideo",
        ".mkv" => "video/x-matroska",
        ".webm" => "video/webm",
        ".mp3" => "audio/mpeg",
        ".m4a" => "audio/mp4",
        ".ogg" => "audio/ogg",
        ".wav" => "audio/wav",
        ".pdf" => "application/pdf",
        ".doc" => "application/msword",
        ".docx" => "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
        _ => "application/octet-stream",
    }
}

fn copy_name(name: &str, width: &str) -> String {
    let stem = name.rfind('.').map_or(name, |dot| &name[..dot]);
    format!("{stem}_{width}.jpg")
}

/// The names of the copies of a stored photo, from narrow to wide.
fn copy_names(name: &str) -> Vec<String> {
    let stem = name.rfind('.').map_or(name, |dot| &name[..dot]);
    let widths = stem.rfind("-w").map_or("", |mark| &stem[mark + 2..]);
    if widths.is_empty() || !widths.bytes().all(|letter| letter.is_ascii_digit() || letter == b'-') {
        return Vec::new();
    }
    widths.split('-').map(|width| copy_name(name, width)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_name_of_a_photo_says_which_copies_it_has() {
        let id = "post/7e2c5d0a-0b1f-4c56-9d5e-1c2b3a4d5e6f";
        assert_eq!(
            copy_names(&format!("{id}-w320-640.png")),
            [format!("{id}-w320-640_320.jpg"), format!("{id}-w320-640_640.jpg")]
        );
        assert!(copy_names(&format!("{id}.png")).is_empty());
        assert!(copy_names("").is_empty());
    }

    #[test]
    fn a_page_with_the_name_of_a_photo_is_refused() {
        let page = Upload { name: "cat.JPG".into(), data: Bytes::from_static(b"<html>") };
        assert!(check_image(&page).is_err());
        let large = Upload { name: "cat.jpg".into(), data: vec![0; 5 * MB + 1].into() };
        assert_eq!(check_image(&large).unwrap_err().message, "file must be 5 MB or less");
    }
}
