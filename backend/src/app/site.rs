//! The built website: its files, their headers and its old addresses.

use super::serve::fixed;
use crate::features::auth::sign_in::COOKIE;
use axum::{
    Router,
    extract::Request,
    http::{HeaderName, HeaderValue, StatusCode, header},
    middleware::{Next, from_fn, map_response},
    response::{IntoResponse, Redirect, Response},
    routing::get,
};
use axum_extra::extract::cookie::CookieJar;
use tower_http::services::{ServeDir, ServeFile};

/// Pages that became parts of others, or went away. Old links keep working.
const MOVED: [(&str, &str); 7] = [
    ("/about/threads", "/about/posts"),
    ("/about/leaderboard", "/about"),
    ("/about/fox", "/about"),
    ("/about/hermes", "/about"),
    ("/leaderboard", "/"),
    ("/connect", "/explore"),
    ("/admin/trending-reports", "/admin/reports"),
];

/// The built website. A page that is not a file is one that the app shows itself.
pub fn website(router: Router, folder: &str) -> Router {
    if folder.is_empty() {
        return router;
    }
    // The names in this folder change when the files do.
    let kept = Router::new()
        .fallback_service(ServeDir::new(format!("{folder}/_app/immutable")).precompressed_br().precompressed_gzip())
        .layer(map_response(async |mut answer: Response| {
            // While a new version starts, an old server does not have its files yet. A CDN that kept this answer
            // for a year would break the site for as long.
            let there = answer.status().is_success() || answer.status() == StatusCode::NOT_MODIFIED;
            let keep = if there { "public, max-age=31536000, immutable" } else { "no-store" };
            answer.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static(keep));
            answer
        }));
    let pages = ServeDir::new(folder)
        .precompressed_br()
        .precompressed_gzip()
        .fallback(ServeFile::new(format!("{folder}/200.html")));
    let pages = Router::new()
        .fallback_service(pages)
        .layer(from_fn(page))
        .layer(fixed(header::CACHE_CONTROL, "no-cache"))
        .layer(fixed(header::CONTENT_SECURITY_POLICY, "frame-ancestors 'none'; object-src 'none'; base-uri 'self'"))
        // Only voice notes may use the microphone.
        .layer(fixed(PERMISSIONS, "camera=(), geolocation=(), microphone=(self)"));
    MOVED
        .into_iter()
        .fold(router, |router, (old, new)| router.route(old, get(async move || Redirect::temporary(new))))
        .nest_service("/_app/immutable", kept)
        .fallback_service(pages)
}

const PERMISSIONS: HeaderName = HeaderName::from_static("permissions-policy");
const ROBOTS: HeaderName = HeaderName::from_static("x-robots-tag");
/// The public pages show the app itself, with made-up people, in a frame.
const DEMO: &str = "/about/demo";

/// The public pages are files made at build time: /about/help is about/help.html. The rest is the app.
async fn page(jar: CookieJar, mut request: Request, next: Next) -> Response {
    let path = request.uri().path().trim_end_matches('/').to_owned();
    let is_file = path.contains('.');
    let public = match path.as_str() {
        // Someone who is signed in has their feed here.
        "" if jar.get(COOKIE).is_none() => Some("/about"),
        "/id" => Some("/id/about"),
        path if is_public(path) && !is_file => Some(path),
        _ => None,
    };
    if public.is_some() && !path.is_empty() && request.uri().path().ends_with('/') {
        // The page names its files from where it stands, so one level deeper it finds none of them.
        let query = request.uri().query().map(|query| format!("?{query}")).unwrap_or_default();
        return Redirect::permanent(&format!("{path}{query}")).into_response();
    }
    if let Some(file) = public.and_then(|page| format!("{page}.html").parse().ok()) {
        *request.uri_mut() = file;
    }
    if path.is_empty() {
        // Both pages of this address are from the same minute, so a date cannot tell them apart.
        request.headers_mut().remove(header::IF_MODIFIED_SINCE);
    }

    let mut answer = next.run(request).await;
    let headers = answer.headers_mut();
    if path.is_empty() {
        headers.append(header::VARY, HeaderValue::from_static("cookie"));
    }
    if path == DEMO {
        headers.insert(header::X_FRAME_OPTIONS, HeaderValue::from_static("SAMEORIGIN"));
        headers.insert(
            header::CONTENT_SECURITY_POLICY,
            HeaderValue::from_static("frame-ancestors 'self'; object-src 'none'; base-uri 'self'"),
        );
    }
    if path == DEMO || (public.is_none() && !is_file) {
        headers.insert(ROBOTS, HeaderValue::from_static("noindex"));
    }
    answer
}

fn is_public(path: &str) -> bool {
    let path = path.strip_prefix("/id").unwrap_or(path);
    path == "/about" || path.starts_with("/about/")
}
