//! Reading requests, and the layers around every route.

mod layers;
mod numbers;

pub use self::{layers::*, numbers::Numbers};

use crate::app::App;
use crate::platform::{
    error::{Error, Result, busy, invalid},
    session::{self, Claims},
};
use axum::{
    extract::{
        FromRequest, FromRequestParts, Multipart, Request,
        rejection::{JsonRejection, PathRejection, QueryRejection},
    },
    http::{StatusCode, request::Parts},
};
use bytes::Bytes;
use ipnet::IpNet;
use serde::Deserialize;
use std::{
    collections::HashMap,
    net::{IpAddr, SocketAddr},
    sync::{Arc, Mutex},
};
use tokio::sync::{Semaphore, SemaphorePermit};

/// The person who is signed in. The route must be behind [`signed_in`].
#[derive(Clone)]
pub struct Me {
    pub id: i64,
    pub claims: Arc<Claims>,
}

impl Me {
    pub fn is_admin(&self) -> bool {
        self.claims.role_name == session::ADMIN
    }
}

impl<S: Send + Sync> FromRequestParts<S> for Me {
    type Rejection = Error;

    async fn from_request_parts(parts: &mut Parts, _: &S) -> Result<Self> {
        parts.extensions.get::<Me>().cloned().ok_or_else(|| signed_out("unauthorized"))
    }
}

fn signed_out(message: &str) -> Error {
    Error::new(StatusCode::UNAUTHORIZED, "signed_out", message)
}

/// JSON of a request.
#[derive(FromRequest)]
#[from_request(via(axum::Json), rejection(Error))]
pub struct Json<T>(pub T);

impl From<JsonRejection> for Error {
    fn from(rejection: JsonRejection) -> Self {
        tracing::debug!("{rejection}");
        invalid("bad_request", "invalid request body")
    }
}

/// Parts of the address.
#[derive(FromRequestParts)]
#[from_request(via(axum::extract::Path), rejection(Error))]
pub struct Path<T>(pub T);

impl From<PathRejection> for Error {
    fn from(_: PathRejection) -> Self {
        invalid("bad_request", "invalid id")
    }
}

/// What comes after the question mark.
#[derive(FromRequestParts)]
#[from_request(via(axum::extract::Query), rejection(Error))]
pub struct Query<T>(pub T);

impl From<QueryRejection> for Error {
    fn from(_: QueryRejection) -> Self {
        invalid("bad_request", "invalid query")
    }
}

/// `?page=2&limit=20`. Values that make no sense become the nearest that does.
pub struct Page {
    pub page: i64,
    pub limit: i64,
}

impl Page {
    pub fn offset(&self) -> i64 {
        (self.page - 1) * self.limit
    }
}

impl<S: Send + Sync> FromRequestParts<S> for Page {
    type Rejection = Error;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self> {
        #[derive(Deserialize)]
        struct Asked {
            page: Option<String>,
            limit: Option<String>,
        }
        let Query(asked) = Query::<Asked>::from_request_parts(parts, state).await?;
        let number = |text: Option<String>, usual| text.and_then(|text| text.parse::<i64>().ok()).unwrap_or(usual);
        Ok(Self { page: number(asked.page, 1).clamp(1, 10_000), limit: number(asked.limit, 20).clamp(1, 100) })
    }
}

/// `?cursor=...&limit=20`, for lists that go on where the last page ended.
#[derive(Deserialize)]
pub struct Cursor {
    #[serde(default)]
    cursor: String,
    limit: Option<i64>,
}

impl Cursor {
    pub fn at(&self) -> &str {
        &self.cursor
    }

    pub fn is_first(&self) -> bool {
        self.cursor.is_empty()
    }

    pub fn limit(&self) -> usize {
        self.limit.filter(|limit| (1..=100).contains(limit)).unwrap_or(20) as usize
    }
}

/// A form, with files or without.
// shortcut: a file waits in memory, and all forms together get at most what `FORMS` and `FORMS_OF_STRANGERS`
// say. Write them to disk when people are often refused.
#[derive(Default)]
pub struct Form {
    texts: HashMap<String, Vec<String>>,
    files: Vec<(String, Upload)>,
    /// Given back when the request is done with its files.
    _place: Option<Place>,
}

/// Megabytes that forms may hold at the same time on one server. A server has 1 GB, and a video is there twice
/// for a moment while the place where it was taken is removed.
static FORMS: Semaphore = Semaphore::const_new(250);

/// The same for people without an account, so they never take the place of a student.
static FORMS_OF_STRANGERS: Semaphore = Semaphore::const_new(60);

/// The photo and the texts of a sign-up.
const MOST_OF_STRANGER: u64 = 6 << 20;

/// Large forms of one person at the same time, so nobody takes the place of everyone.
const FORMS_OF_ONE: usize = 3;

/// Who sends a large form now, once for each form.
static SENDING: Mutex<Vec<i64>> = Mutex::new(Vec::new());

struct Place {
    _memory: SemaphorePermit<'static>,
    person: Option<i64>,
}

impl Drop for Place {
    fn drop(&mut self) {
        let mut sending = SENDING.lock().unwrap();
        if let Some(at) = sending.iter().position(|one| Some(*one) == self.person) {
            sending.swap_remove(at);
        }
    }
}

/// Reserves the memory for a form before it is read. A form up to a megabyte is as small as any other request
/// and always gets in, so a post or a sign-up without a photo works also when large files arrive.
fn reserve(memory: &'static Semaphore, person: Option<i64>, size: u64) -> Result<Option<Place>> {
    if size <= 1 << 20 {
        return Ok(None);
    }
    let taken = memory.try_acquire_many(size.div_ceil(1 << 20) as u32).map_err(|_| busy())?;
    if let Some(person) = person {
        let mut sending = SENDING.lock().unwrap();
        if sending.iter().filter(|one| **one == person).count() >= FORMS_OF_ONE {
            return Err(busy());
        }
        sending.push(person);
    }
    Ok(Some(Place { _memory: taken, person }))
}

#[derive(Clone)]
pub struct Upload {
    pub name: String,
    pub data: Bytes,
}

impl Upload {
    /// ".jpg", in small letters. Empty when the name has none.
    pub fn extension(&self) -> String {
        match self.name.rfind('.') {
            Some(dot) => self.name[dot..].to_ascii_lowercase(),
            None => String::new(),
        }
    }
}

impl Form {
    /// Empty when the field was not sent.
    pub fn text(&self, name: &str) -> &str {
        self.sent(name).unwrap_or_default()
    }

    /// None when the field was not sent.
    pub fn sent(&self, name: &str) -> Option<&str> {
        self.texts.get(name)?.first().map(String::as_str)
    }

    pub fn texts(&self, name: &str) -> &[String] {
        self.texts.get(name).map(Vec::as_slice).unwrap_or_default()
    }

    pub fn file(&self, name: &str) -> Option<&Upload> {
        self.files.iter().find(|(field, _)| field == name).map(|(_, file)| file)
    }

    pub fn files(&self, name: &str) -> Vec<Upload> {
        self.files.iter().filter(|(field, _)| field == name).map(|(_, file)| file.clone()).collect()
    }

    /// A number in a field. None when the field is empty or not there.
    pub fn number(&self, name: &str) -> Result<Option<i64>> {
        match self.text(name).trim() {
            "" => Ok(None),
            text => text.parse().map(Some).map_err(|_| invalid("bad_request", format!("invalid {name}"))),
        }
    }
}

impl<S: Send + Sync> FromRequest<S> for Form {
    type Rejection = Error;

    async fn from_request(request: Request, state: &S) -> Result<Self> {
        let wrong = |_| invalid("bad_request", "invalid form");
        let person = request.extensions().get::<Me>().map(|me| me.id);
        let size = layers::length(request.headers()).unwrap_or(MOST_UPLOAD);
        if person.is_none() && size > MOST_OF_STRANGER {
            return Err(Error::new(StatusCode::PAYLOAD_TOO_LARGE, "file_too_large", "file is too large"));
        }
        let place = reserve(if person.is_some() { &FORMS } else { &FORMS_OF_STRANGERS }, person, size)?;
        let mut fields =
            Multipart::from_request(request, state).await.map_err(|_| invalid("bad_request", "invalid form"))?;
        let mut form = Self { _place: place, ..Self::default() };
        while let Some(field) = fields.next_field().await.map_err(wrong)? {
            let name = field.name().unwrap_or_default().to_owned();
            if let Some(file) = field.file_name().map(str::to_owned) {
                let data = field.bytes().await.map_err(wrong)?;
                form.files.push((name, Upload { name: file, data }));
            } else {
                // A browser sends each line break as two characters, and then a text that just fits
                // would count as too long.
                let text = field.text().await.map_err(wrong)?.replace("\r\n", "\n");
                form.texts.entry(name).or_default().push(text);
            }
        }
        Ok(form)
    }
}

/// The address of the visitor. Behind trusted proxies it is the last address in X-Forwarded-For that is
/// not one of ours. Earlier ones are typed by the client and can be false.
pub struct ClientIp(pub String);

impl FromRequestParts<App> for ClientIp {
    type Rejection = Error;

    async fn from_request_parts(parts: &mut Parts, app: &App) -> Result<Self> {
        let remote = parts.extensions.get::<SocketAddr>().map_or(IpAddr::from([0, 0, 0, 0]), SocketAddr::ip);
        let forwarded = parts.headers.get("x-forwarded-for").and_then(|value| value.to_str().ok());
        Ok(Self(client_ip(remote, forwarded.unwrap_or_default(), &app.config.trusted_proxies).to_string()))
    }
}

fn client_ip(remote: IpAddr, forwarded: &str, proxies: &[IpNet]) -> IpAddr {
    let ours = |address: IpAddr| proxies.iter().any(|proxy| proxy.contains(&address.to_canonical()));
    if !ours(remote) {
        return remote.to_canonical();
    }
    for hop in forwarded.rsplit(',') {
        match hop.trim().parse::<IpAddr>() {
            Ok(address) if ours(address) => {}
            Ok(address) => return address,
            Err(_) => break,
        }
    }
    remote.to_canonical()
}

/// The answer when there is nothing more to say.
pub fn done(message: &str) -> Result<axum::Json<serde_json::Value>> {
    Ok(axum::Json(serde_json::json!({ "message": message })))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn large_forms_wait_for_memory_and_small_ones_do_not() {
        static MEMORY: Semaphore = Semaphore::const_new(30);
        let first = reserve(&MEMORY, None, 25 << 20).unwrap();
        assert_eq!(reserve(&MEMORY, None, 10 << 20).err().unwrap().code, "try_again");
        assert!(reserve(&MEMORY, None, 1 << 20).unwrap().is_none(), "a form without a large file");
        drop(first);
        assert!(reserve(&MEMORY, None, 10 << 20).unwrap().is_some());
    }

    #[test]
    fn one_person_does_not_take_the_place_of_others() {
        static MEMORY: Semaphore = Semaphore::const_new(30);
        let mut open: Vec<_> = (0..FORMS_OF_ONE).map(|_| reserve(&MEMORY, Some(-1), 2 << 20).unwrap()).collect();
        assert_eq!(reserve(&MEMORY, Some(-1), 2 << 20).err().unwrap().code, "try_again");
        open.push(reserve(&MEMORY, Some(-2), 2 << 20).unwrap());
        assert_eq!(MEMORY.available_permits(), 22, "a refused form keeps nothing");
        open.remove(0);
        assert!(reserve(&MEMORY, Some(-1), 2 << 20).unwrap().is_some());
    }

    #[test]
    fn a_false_address_in_front_is_ignored() {
        let proxies = ["10.0.0.0/8".parse().unwrap()];
        for (name, remote, forwarded, want) in [
            ("a direct visitor cannot pick an address", "203.0.113.9", "1.1.1.1", "203.0.113.9"),
            ("one proxy", "10.0.0.2", "203.0.113.9", "203.0.113.9"),
            ("a false address in front", "10.0.0.2", "1.1.1.1, 203.0.113.9", "203.0.113.9"),
            ("two proxies", "10.0.0.2", "203.0.113.9, 10.0.0.3", "203.0.113.9"),
            ("a broken header", "10.0.0.2", "hello", "10.0.0.2"),
            ("no header", "10.0.0.2", "", "10.0.0.2"),
            ("IPv4 written as IPv6", "::ffff:10.0.0.2", "203.0.113.9", "203.0.113.9"),
        ] {
            assert_eq!(client_ip(remote.parse().unwrap(), forwarded, &proxies).to_string(), want, "{name}");
        }
    }
}
