//! The built website: its files, their headers and its old addresses.

use super::serve::fixed;
use axum::{
    Router,
    extract::Request,
    http::{HeaderName, header},
    middleware::map_request,
    response::Redirect,
    routing::get,
};
use tower_http::services::{ServeDir, ServeFile};

/// Pages that became parts of others, or went away. Old links keep working.
const MOVED: [(&str, &str); 13] = [
    ("/about/mission", "/about"),
    ("/about/company", "/about"),
    ("/about/use-cases", "/about"),
    ("/about/threads", "/about"),
    ("/about/communities", "/about"),
    ("/about/messages", "/about"),
    ("/about/events", "/about"),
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
        .layer(fixed(header::CACHE_CONTROL, "public, max-age=31536000, immutable"));
    let pages = ServeDir::new(folder)
        .precompressed_br()
        .precompressed_gzip()
        .fallback(ServeFile::new(format!("{folder}/200.html")));
    let pages = Router::new()
        .fallback_service(pages)
        .layer(map_request(to_file))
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

/// The pages of /about are files made at build time: /about/help is about/help.html.
async fn to_file(mut request: Request) -> Request {
    let path = request.uri().path().trim_end_matches('/');
    if (path == "/about" || path.starts_with("/about/"))
        && !path.contains('.')
        && let Ok(file) = format!("{path}.html").parse()
    {
        *request.uri_mut() = file;
    }
    request
}
