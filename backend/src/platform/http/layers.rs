//! What every request passes before its route: sign-in, limits, uploads, and one answer for a repeated request.

use super::{ClientIp, Me, signed_out};
use crate::app::App;
use crate::platform::{
    error::{Error, Result, busy, forbidden, internal},
    limits::Limit,
    session,
};
use axum::{
    body::{Body, to_bytes},
    extract::{Request, State},
    http::{HeaderMap, HeaderValue, Method, StatusCode, header},
    middleware::Next,
    response::{IntoResponse, Response},
};
use bytes::Bytes;
use futures_util::{Stream, StreamExt, stream};
use std::{
    sync::{Arc, Mutex},
    time::Duration,
};
use tokio::sync::Semaphore;
use tracing::{Instrument, Span};

const WRITES: Limit = Limit::new("user_write", 240, 60);

const UPLOADED: Limit = Limit::new("user_upload", 1 << 30, 24 * 60 * 60);

const MOST_BODY: u64 = 1 << 20;

pub const MOST_UPLOAD: u64 = 25 << 20;

const BODY_TIME: Duration = Duration::from_secs(15);

/// Enough for the largest file on a slow phone connection.
const UPLOAD_TIME: Duration = Duration::from_secs(3 * 60);

/// A sender that is quiet for this long is gone, and gives its memory back.
const QUIET: Duration = Duration::from_secs(30);

const ONCE_WORKING: Duration = Duration::from_secs(6 * 60); // longer than an upload and storing it

const ONCE_KEPT: Duration = Duration::from_secs(10 * 60);

pub fn bearer(headers: &HeaderMap) -> Option<&str> {
    headers.get(header::AUTHORIZATION)?.to_str().ok()?.strip_prefix("Bearer ")
}

fn is_form(headers: &HeaderMap) -> bool {
    headers
        .get(header::CONTENT_TYPE)
        .and_then(|kind| kind.to_str().ok())
        .is_some_and(|kind| kind.get(..19).is_some_and(|start| start.eq_ignore_ascii_case("multipart/form-data")))
}

pub(super) fn length(headers: &HeaderMap) -> Option<u64> {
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
        Err(_) => Err(busy()),
    }
}

pub async fn signed_in(State(app): State<App>, mut request: Request, next: Next) -> Result<Response> {
    let me = who(&app, bearer(request.headers())).await?;
    Span::current().record("user_id", me.id);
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

/// How many requests one server works on at the same time.
#[derive(Clone)]
pub struct Places(Arc<Semaphore>);

impl Places {
    pub fn new(places: usize) -> Self {
        Self(Arc::new(Semaphore::new(places)))
    }

    /// Refuses at once when all places are taken. In a queue everyone would wait until nobody wants the
    /// answer any more. A request with a body is not counted: a slow sender would keep the place, and a
    /// new post matters more than one more page.
    pub async fn take(State(places): State<Self>, request: Request, next: Next) -> Response {
        let headers = request.headers();
        if headers.contains_key(header::TRANSFER_ENCODING) || length(headers).is_some_and(|size| size > 0) {
            return next.run(request).await;
        }
        let Ok(_place) = places.0.try_acquire() else { return busy().into_response() };
        next.run(request).await
    }
}

/// Every line that is logged for a request says which one it was, and whose.
pub async fn named(request: Request, next: Next) -> Response {
    let (method, path) = (request.method(), request.uri().path());
    let span = tracing::info_span!("request", %method, path, user_id = tracing::field::Empty);
    next.run(request).instrument(span).await
}

/// Finishes a change also when the person closes the app before the answer. Otherwise the work would stop
/// anywhere: after the change is saved, but before old copies are forgotten and others are told.
pub async fn finished(State(app): State<App>, request: Request, next: Next) -> Response {
    if request.method() == Method::GET {
        return next.run(request).await;
    }
    match app.tasks.spawn(next.run(request).in_current_span()).await {
        Ok(answer) => answer,
        Err(crash) => std::panic::resume_unwind(crash.into_panic()),
    }
}

/// Behind [`signed_in`]. It also writes down every change that an admin makes.
pub async fn admins_only(
    State(app): State<App>,
    ip: ClientIp,
    me: Me,
    request: Request,
    next: Next,
) -> Result<Response> {
    if !me.is_admin() {
        return Err(forbidden("admins_only", "admin access required"));
    }
    let (method, path) = (request.method().clone(), request.uri().path().to_owned());
    let answer = next.run(request).await;
    if method != Method::GET && answer.status().as_u16() < 400 {
        tracing::info!("AUDIT {method} {path} admin_id={} ip={}", me.id, ip.0);
        let action = format!("{method} {path}");
        let kept = sqlx::query!("INSERT INTO admin_actions (admin_id, action) VALUES ($1, $2)", me.id, action);
        if let Err(error) = kept.execute(&app.write).await {
            tracing::error!("an action of an admin is only in the log: {error}");
        }
    }
    Ok(answer)
}

/// Lets a request in before its body has arrived, so the sign-in check comes first. How much memory all forms
/// may take together is decided where they are read, in `Form`. What a refused request still sends is thrown
/// away: the browser then gets the answer instead of a broken connection.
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

/// The same stream, which breaks when the time is over or nothing comes any more.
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
            () = async { tokio::select! { () = &mut limit => {}, () = tokio::time::sleep(QUIET) => {} } } => Some((Err(axum::Error::new("the body came too slowly")), (body, limit, true))),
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
        let body = to_bytes(body, MOST_UPLOAD as usize).await.map_err(internal)?;
        if app.cache.set(&key, &String::from_utf8_lossy(&body), ONCE_KEPT).await.is_err() {
            app.cache.delete(&[key]).await;
        }
        return Ok(Response::from_parts(parts, Body::from(body)));
    }
    app.cache.delete(&[key]).await; // refused or broken: the next try is a new one
    Ok(answer)
}
