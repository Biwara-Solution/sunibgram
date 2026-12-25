//! What is inside a file, and the small copies of photos that the lists load.

use std::io::Cursor;

use bytes::Bytes;
use image::{DynamicImage, ImageReader, codecs::jpeg::JpegEncoder, imageops::FilterType};
use tokio::sync::Semaphore;

use super::error::{Result, internal, invalid};

/// The app sends at most 1920 px. A larger photo is kept without copies, because opening it takes a lot
/// of memory: 25 million pixels are about 100 MB.
const MOST_PIXELS: u64 = 25_000_000;

/// Photos that are made smaller at the same time.
static RESIZING: Semaphore = Semaphore::const_new(4);

/// The kind of a file by its first bytes. The name and what the sender says about it can be false.
pub fn kind(data: &[u8]) -> Result<&'static str> {
    if data.is_empty() {
        return Err(invalid("file_empty", "file is empty"));
    }
    let at = |place: usize, bytes: &[u8]| data.get(place..).is_some_and(|rest| rest.starts_with(bytes));
    Ok(if at(0, b"\xff\xd8\xff") {
        "image/jpeg"
    } else if at(0, b"\x89PNG\r\n\x1a\n") {
        "image/png"
    } else if at(0, b"GIF87a") || at(0, b"GIF89a") {
        "image/gif"
    } else if at(0, b"RIFF") && at(8, b"WEBP") {
        "image/webp"
    } else if at(0, b"RIFF") && at(8, b"AVI ") {
        "video/x-msvideo"
    } else if at(0, b"RIFF") && at(8, b"WAVE") {
        "audio/wav"
    } else if at(4, b"ftypqt") {
        "video/quicktime"
    } else if at(4, b"ftypM4A") {
        "audio/mp4"
    } else if at(4, b"ftyp") {
        "video/mp4"
    } else if at(0, b"\x1a\x45\xdf\xa3") {
        "video/webm"
    } else if at(0, b"OggS") {
        "audio/ogg"
    } else if at(0, b"ID3") || (data[0] == 0xff && data.get(1).is_some_and(|byte| byte & 0xe0 == 0xe0)) {
        "audio/mpeg"
    } else {
        "application/octet-stream"
    })
}

/// Width and height. 0 and 0 for a video, or a photo that cannot be read.
pub fn size(data: &[u8]) -> (i32, i32) {
    if data.starts_with(b"GIF8") && data.len() > 10 {
        let side = |place| i32::from(u16::from_le_bytes([data[place], data[place + 1]]));
        return (side(6), side(8));
    }
    match dimensions(data) {
        Some((width, height)) => (width as i32, height as i32),
        None => (0, 0),
    }
}

fn dimensions(data: &[u8]) -> Option<(u32, u32)> {
    ImageReader::new(Cursor::new(data)).with_guessed_format().ok()?.into_dimensions().ok()
}

/// Makes the copies of a photo, as (width, JPEG). None of a video, a picture with see-through parts
/// (JPEG would paint them black) or a photo that is stored turned, because the copy loses the turn.
pub async fn copies(data: Bytes, widths: &'static [u32]) -> Result<Vec<(u32, Bytes)>> {
    let Some(smallest) = widths.first() else { return Ok(Vec::new()) };
    let start = &data[..data.len().min(64 << 10)];
    let turned = start.windows(6).any(|part| part == b"Exif\0\0");
    match dimensions(&data) {
        Some((width, height))
            if !turned && width > *smallest && pixels(width, height) <= MOST_PIXELS && !hides_a_large_photo(&data) => {}
        _ => return Ok(Vec::new()),
    }
    let _turn = RESIZING.acquire().await.map_err(internal)?;
    tokio::task::spawn_blocking(move || shrink(&data, widths)).await.map_err(internal)?
}

fn pixels(width: u32, height: u32) -> u64 {
    u64::from(width) * u64::from(height)
}

/// A WebP says its size twice: around the photo and in the photo. The decoder believes the inner one and
/// takes memory for it before it compares the two.
fn hides_a_large_photo(data: &[u8]) -> bool {
    kind(data).is_ok_and(|kind| kind == "image/webp")
        && data.windows(18).any(|part| {
            let side = |place| u32::from(u16::from_le_bytes([part[place], part[place + 1]]) & 0x3fff);
            // The name and length of the part, 3 bytes, the start code, and then the size.
            part.starts_with(b"VP8 ") && part[11..14] == *b"\x9d\x01\x2a" && pixels(side(14), side(16)) > MOST_PIXELS
        })
}

fn shrink(data: &[u8], widths: &[u32]) -> Result<Vec<(u32, Bytes)>> {
    // A damaged file: the full photo is stored as it is.
    let Ok(photo) = image::load_from_memory(data) else { return Ok(Vec::new()) };
    if photo.color().has_alpha() && photo.to_rgba8().pixels().any(|pixel| pixel[3] < 255) {
        return Ok(Vec::new());
    }
    let (full, height) = (photo.width(), photo.height());
    let mut photo = DynamicImage::ImageRgb8(photo.into_rgb8());
    let mut copies = Vec::new();
    // From wide to narrow, each from the one before: that takes half the time.
    for width in widths.iter().rev().copied().filter(|width| *width < full) {
        let height = (u64::from(height) * u64::from(width) / u64::from(full)).max(1) as u32;
        photo = photo.resize_exact(width, height, FilterType::Triangle);
        let mut jpeg = Vec::new();
        photo.write_with_encoder(JpegEncoder::new_with_quality(&mut jpeg, 80)).map_err(internal)?;
        copies.push((width, jpeg.into()));
    }
    copies.reverse();
    Ok(copies)
}

/// A video without the notes that a phone writes into it, such as the place where it was taken. The
/// boxes that hold them keep their size and are renamed to "free", which players skip.
pub fn without_place(video: Bytes) -> Bytes {
    let mut names = Vec::new();
    find_notes(&video, 0, video.len(), 0, &mut names);
    if names.is_empty() {
        return video;
    }
    let mut video = Vec::from(video);
    for name in names {
        video[name..name + 4].copy_from_slice(b"free");
    }
    video.into()
}

fn find_notes(video: &[u8], mut from: usize, to: usize, depth: u8, names: &mut Vec<usize>) {
    while from + 8 <= to {
        let number = |place: usize| u32::from_be_bytes(video[place..place + 4].try_into().unwrap()) as usize;
        let (length, start) = match number(from) {
            0 => (to - from, 8),
            1 if from + 16 <= to => (number(from + 8) << 32 | number(from + 12), 16),
            length => (length, 8),
        };
        if length < start || length > to - from {
            return; // damaged, or not a video
        }
        match &video[from + 4..from + 8] {
            b"udta" | b"meta" | b"uuid" => names.push(from + 4),
            b"moov" | b"trak" if depth < 2 => find_notes(video, from + start, from + length, depth + 1, names),
            _ => {}
        }
        from += length;
    }
}

#[cfg(test)]
mod tests {
    use image::{ImageFormat, Rgba, RgbaImage};

    use super::*;

    fn photo(width: u32, height: u32, format: ImageFormat) -> Bytes {
        let mut out = Cursor::new(Vec::new());
        DynamicImage::new_rgb8(width, height).write_to(&mut out, format).unwrap();
        out.into_inner().into()
    }

    #[tokio::test]
    async fn a_photo_gets_only_smaller_copies() {
        let copies = copies(photo(800, 600, ImageFormat::Jpeg), &[320, 640, 1080]).await.unwrap();
        let sizes: Vec<_> = copies.iter().map(|(width, jpeg)| (*width, size(jpeg))).collect();
        assert_eq!(sizes, [(320, (320, 240)), (640, (640, 480))]);
    }

    #[tokio::test]
    async fn some_pictures_get_no_copies() {
        let small = photo(300, 300, ImageFormat::Jpeg);
        assert!(copies(small, &[320]).await.unwrap().is_empty(), "small already");

        let mut out = Cursor::new(Vec::new());
        let glass = RgbaImage::from_pixel(800, 10, Rgba([0, 0, 0, 100]));
        DynamicImage::ImageRgba8(glass).write_to(&mut out, ImageFormat::Png).unwrap();
        assert!(copies(out.into_inner().into(), &[320]).await.unwrap().is_empty(), "see-through");

        let mut turned = photo(800, 600, ImageFormat::Jpeg).to_vec();
        turned.splice(2..2, *b"\xff\xe1\x00\x08Exif\0\0");
        assert!(copies(turned.into(), &[320]).await.unwrap().is_empty(), "stored turned");

        assert!(copies(Bytes::from_static(b"\0\0\0\x18ftypmp42"), &[320]).await.unwrap().is_empty(), "a video");
    }

    #[tokio::test]
    async fn a_webp_with_a_false_size_is_not_opened() {
        let webp = |inner: u16| {
            let inner = inner.to_le_bytes();
            let photo = [&b"\x10\0\0\x9d\x01\x2a"[..], &inner, &inner, &[0; 6]].concat();
            let around = b"VP8X\x0a\0\0\0\0\0\0\0\xe7\x03\0\xe7\x03\0"; // 1000 x 1000
            let parts = [&b"WEBP"[..], around, b"VP8 ", &(photo.len() as u32).to_le_bytes(), &photo].concat();
            Bytes::from([&b"RIFF"[..], &(parts.len() as u32).to_le_bytes(), &parts].concat())
        };
        assert_eq!(size(&webp(16383)), (1000, 1000));
        assert!(hides_a_large_photo(&webp(16383)) && !hides_a_large_photo(&webp(1000)));
        assert!(copies(webp(16383), &[320]).await.unwrap().is_empty());
    }

    #[test]
    fn sizes_come_from_the_start_of_the_file() {
        assert_eq!(size(&photo(640, 480, ImageFormat::Jpeg)), (640, 480));
        assert_eq!(size(&photo(640, 480, ImageFormat::WebP)), (640, 480));
        assert_eq!(size(b"GIF89a\x80\x02\xe0\x01\0\0\0"), (640, 480));
        assert_eq!(size(b"\0\0\0\x18ftypmp42 and some film"), (0, 0));
    }

    #[test]
    fn a_page_is_no_photo() {
        assert_eq!(kind(b"<html><script>").unwrap(), "application/octet-stream");
        assert_eq!(kind(b"\0\0\0\x14ftypqt  \0\0\0\0").unwrap(), "video/quicktime");
        assert_eq!(kind(&photo(9, 9, ImageFormat::Png)).unwrap(), "image/png");
        assert!(kind(b"").is_err());
    }

    fn part(name: &[u8; 4], inside: &[u8]) -> Vec<u8> {
        [&(inside.len() as u32 + 8).to_be_bytes()[..], name, inside].concat()
    }

    #[test]
    fn a_video_does_not_tell_where_it_was_taken() {
        let track = part(b"trak", &part(b"udta", b"place 1"));
        let film = part(b"moov", &[part(b"mvhd", b"length"), track, part(b"udta", b"place 2")].concat());
        let video: Bytes = [part(b"ftyp", b"mp42"), film, part(b"mdat", b"udta")].concat().into();
        let clean = without_place(video.clone());
        assert_eq!(clean.len(), video.len());
        let count = |name: &[u8]| clean.windows(4).filter(|part| *part == name).count();
        assert_eq!((count(b"free"), count(b"udta")), (2, 1), "only the film itself still has these letters");

        let damaged = Bytes::from_static(b"\0\0\xff\xffmoov");
        assert_eq!(without_place(damaged.clone()), damaged);
    }
}
