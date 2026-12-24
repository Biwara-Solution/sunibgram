//! Reading requests, and the layers around every route.

use std::{
    collections::HashMap,
    net::{IpAddr, SocketAddr},
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

use axum::{
    body::{Body, to_bytes},
    extract::{
        FromRequest, FromRequestParts, MatchedPath, Multipart, Request, State,
        rejection::{JsonRejection, PathRejection, QueryRejection},
    },
    http::{HeaderMap, HeaderValue, Method, StatusCode, header, request::Parts},
    middleware::Next,
    response::{IntoResponse, Response},
};
use bytes::Bytes;
use futures_util::{Stream, StreamExt, stream};
use ipnet::IpNet;
use serde::Deserialize;

use super::{
    error::{Error, Result, forbidden, invalid},
    limits::Limit,
    session::{self, Claims},
};
use crate::app::App;

const WRITES: Limit = Limit::new("user_write", 240, 60);
const UPLOADED: Limit = Limit::new("user_upload", 1 << 30, 24 * 60 * 60);

const MOST_BODY: u64 = 1 << 20;
pub const MOST_UPLOAD: u64 = 25 << 20;
const BODY_TIME: Duration = Duration::from_secs(15);
/// Enough for the largest file on a slow phone connection.
const UPLOAD_TIME: Duration = Duration::from_secs(3 * 60);

const ONCE_WORKING: Duration = Duration::from_secs(4 * 60); // longer than the longest request
const ONCE_KEPT: Duration = Duration::from_secs(10 * 60);

// Reading requests ------------------------------------------------------------------------------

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
// shortcut: a file waits in memory, at most 25 MB a request. Write it to disk when many large videos
// arrive at once.
#[derive(Default)]
pub struct Form {
    texts: HashMap<String, Vec<String>>,
    files: Vec<(String, Upload)>,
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
        let mut fields =
            Multipart::from_request(request, state).await.map_err(|_| invalid("bad_request", "invalid form"))?;
        let mut form = Self::default();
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

// Layers ----------------------------------------------------------------------------------------

pub fn bearer(headers: &HeaderMap) -> Option<&str> {
    headers.get(header::AUTHORIZATION)?.to_str().ok()?.strip_prefix("Bearer ")
}

fn is_form(headers: &HeaderMap) -> bool {
    headers
        .get(header::CONTENT_TYPE)
        .and_then(|kind| kind.to_str().ok())
        .is_some_and(|kind| kind.starts_with("multipart/form-data"))
}

fn length(headers: &HeaderMap) -> Option<u64> {
    headers.get(header::CONTENT_LENGTH)?.to_str().ok()?.parse().ok()
}

/// Checks a token and its session.
pub async fn who(app: &App, token: Option<&str>) -> Result<Me> {
    let token = token.ok_or_else(|| signed_out("missing or invalid Authorization header"))?;
    let claims =
        session::read_token(&app.config.jwt_secret, token).ok_or_else(|| signed_out("invalid or expired token"))?;
    match session::find(app, &claims.sid).await {
        Ok(Some(user)) if user == claims.user_id => Ok(Me { id: user, claims: Arc::new(claims) }),
        Ok(_) => Err(signed_out("session ended")),
        // The app signs people out for 401, and nobody knows here whether they are.
        Err(_) => Err(Error::new(StatusCode::SERVICE_UNAVAILABLE, "try_again", "try again in a moment")),
    }
}

pub async fn signed_in(State(app): State<App>, mut request: Request, next: Next) -> Result<Response> {
    let me = who(&app, bearer(request.headers())).await?;
    if request.method() != Method::GET {
        WRITES.allow(&app.cache, me.id).await?;
        if is_form(request.headers()) {
            let size = length(request.headers()).unwrap_or(0) as i64;
            UPLOADED.allow_many(&app.cache, me.id, size).await?;
        }
    }
    request.extensions_mut().insert(me);
    Ok(next.run(request).await)
}

/// Behind [`signed_in`]. It also writes down every change that an admin makes.
pub async fn admins_only(ip: ClientIp, me: Me, request: Request, next: Next) -> Result<Response> {
    if !me.is_admin() {
        return Err(forbidden("admins_only", "admin access required"));
    }
    let (method, path) = (request.method().clone(), request.uri().path().to_owned());
    let answer = next.run(request).await;
    if method != Method::GET && answer.status().as_u16() < 400 {
        tracing::info!("AUDIT {method} {path} admin_id={} ip={}", me.id, ip.0);
    }
    Ok(answer)
}

/// Lets a request in before its body has arrived, so the sign-in check comes first and strangers cannot
/// fill the memory. What a refused request still sends is thrown away: the browser then gets the
/// answer instead of a broken connection.
pub async fn uploads(request: Request, next: Next) -> Response {
    let refuse = |status, code, message| {
        let mut answer = Error::new(status, code, message).into_response();
        answer.headers_mut().insert(header::CONNECTION, HeaderValue::from_static("close"));
        answer
    };
    let headers = request.headers();
    let form = is_form(headers);
    if headers.contains_key(header::TRANSFER_ENCODING) {
        return refuse(StatusCode::LENGTH_REQUIRED, "length_required", "content length is required");
    }
    let size = length(headers).unwrap_or(0);
    if size > if form { MOST_UPLOAD } else { MOST_BODY } {
        return refuse(StatusCode::PAYLOAD_TOO_LARGE, "file_too_large", "file is too large");
    }
    if size == 0 {
        return next.run(request).await;
    }
    let (parts, body) = request.into_parts();
    let limit = tokio::time::sleep(if form { UPLOAD_TIME } else { BODY_TIME });
    let rest = Arc::new(Mutex::new(Box::pin(until(body.into_data_stream(), limit).fuse())));
    let shared = rest.clone();
    let body = Body::from_stream(stream::poll_fn(move |context| shared.lock().unwrap().poll_next_unpin(context)));
    let answer = next.run(Request::from_parts(parts, body)).await;
    while let Some(Ok(_)) = stream::poll_fn(|context| rest.lock().unwrap().poll_next_unpin(context)).next().await {}
    answer
}

/// The same stream, which breaks when the time is over.
fn until(
    body: impl Stream<Item = Result<Bytes, axum::Error>> + Unpin,
    limit: tokio::time::Sleep,
) -> impl Stream<Item = Result<Bytes, axum::Error>> {
    stream::unfold((body, Box::pin(limit), false), async |(mut body, mut limit, over)| {
        if over {
            return None;
        }
        tokio::select! {
            part = body.next() => part.map(|part| (part, (body, limit, false))),
            () = &mut limit => Some((Err(axum::Error::new("the body came too slowly")), (body, limit, true))),
        }
    })
}

/// Gives a repeated request the answer of the first one. The app sends the same key when it tries again,
/// so a post or message is not made twice when only the answer was lost. Behind [`signed_in`].
pub async fn once(State(app): State<App>, me: Me, request: Request, next: Next) -> Result<Response> {
    let sent = request.headers().get("idempotency-key").and_then(|key| key.to_str().ok());
    let Some(sent) = sent.filter(|key| key.len() == 36) else {
        return Ok(next.run(request).await);
    };
    let key = format!("once:{}:{sent}", me.id);
    match app.cache.set_new(&key, &"", ONCE_WORKING).await {
        Err(_) => return Ok(next.run(request).await), // without Redis the app still works
        Ok(true) => {}
        Ok(false) => {
            return match app.cache.get::<String>(&key).await.filter(|answer| !answer.is_empty()) {
                Some(answer) => {
                    Ok((StatusCode::CREATED, [(header::CONTENT_TYPE, "application/json")], answer).into_response())
                }
                None => Err(Error::new(StatusCode::CONFLICT, "still_sending", "this is still being sent")),
            };
        }
    }
    let answer = next.run(request).await;
    if answer.status() == StatusCode::CREATED {
        let (parts, body) = answer.into_parts();
        let body = to_bytes(body, MOST_UPLOAD as usize).await.map_err(super::error::internal)?;
        if app.cache.set(&key, &String::from_utf8_lossy(&body), ONCE_KEPT).await.is_err() {
            app.cache.delete(&[key]).await;
        }
        return Ok(Response::from_parts(parts, Body::from(body)));
    }
    app.cache.delete(&[key]).await; // refused or broken: the next try is a new one
    Ok(answer)
}

// Numbers ---------------------------------------------------------------------------------------

const TIMES: [u64; 10] = [10, 25, 50, 100, 200, 300, 500, 1000, 3000, 10_000]; // milliseconds

/// Counts requests, for one line in the log every minute.
#[derive(Clone, Default)]
pub struct Numbers(Arc<Mutex<Counted>>);

#[derive(Default)]
struct Counted {
    requests: u64,
    failed: u64,
    within: [u64; TIMES.len() + 1],
    routes: HashMap<String, (u64, Duration)>,
}

impl Numbers {
    pub async fn count(State(numbers): State<Self>, request: Request, next: Next) -> Response {
        let start = Instant::now();
        let path = request.extensions().get::<MatchedPath>().map_or("other", MatchedPath::as_str);
        let route = format!("{} {path}", request.method());
        let answer = next.run(request).await;
        numbers.add(route, answer.status().as_u16(), start.elapsed());
        answer
    }

    fn add(&self, route: String, status: u16, took: Duration) {
        let mut counted = self.0.lock().unwrap();
        counted.requests += 1;
        counted.failed += u64::from(status >= 500);
        let slot = TIMES.iter().position(|limit| took <= Duration::from_millis(*limit)).unwrap_or(TIMES.len());
        counted.within[slot] += 1;
        let (requests, total) = counted.routes.entry(route).or_default();
        *requests += 1;
        *total += took;
    }

    /// Describes the requests since the last call. None when there were none.
    pub fn line(&self) -> Option<String> {
        let counted = std::mem::take(&mut *self.0.lock().unwrap());
        let mut seen = 0;
        let slot = counted.within.iter().position(|slot| {
            seen += slot;
            seen * 100 >= counted.requests * 95
        })?;
        let speed = match TIMES.get(slot) {
            Some(limit) => format!("within {limit}"),
            None => format!("over {}", TIMES[TIMES.len() - 1]),
        };
        let (route, (times, total)) = counted.routes.iter().max_by_key(|(_, (_, total))| *total)?;
        Some(format!(
            "last minute: {} requests, {} failed, 95 of 100 {speed} ms, most time in {route} ({times} times, {} ms each)",
            counted.requests,
            counted.failed,
            total.as_millis() / u128::from(*times),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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

    #[test]
    fn the_line_of_a_minute() {
        let numbers = Numbers::default();
        assert_eq!(numbers.line(), None, "a quiet minute");
        for _ in 0..95 {
            numbers.add("GET /a".into(), 200, Duration::from_millis(40));
        }
        for _ in 0..5 {
            numbers.add("GET /slow".into(), 500, Duration::from_secs(4));
        }
        assert_eq!(
            numbers.line().unwrap(),
            "last minute: 100 requests, 5 failed, 95 of 100 within 50 ms, most time in GET /slow (5 times, 4000 ms each)"
        );
        numbers.add("GET /a".into(), 200, Duration::from_secs(20));
        assert_eq!(
            numbers.line().unwrap(),
            "last minute: 1 requests, 0 failed, 95 of 100 over 10000 ms, most time in GET /a (1 times, 20000 ms each)"
        );
    }
}
