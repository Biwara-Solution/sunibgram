use crate::{
    app::App,
    platform::{
        error::{Result, forbidden},
        http::ClientIp,
        limits::Limit,
    },
};
use axum::{
    extract::{Request, State},
    http::header,
    middleware::Next,
    response::Response,
};

const FROM_ADDRESS: Limit = Limit::new("auth_ip", 3000, 5 * 60);

pub(super) async fn few_from_one_address(
    State(app): State<App>,
    ip: ClientIp,
    request: Request,
    next: Next,
) -> Result<Response> {
    FROM_ADDRESS.allow(&app.cache, ip.0).await?;
    Ok(next.run(request).await)
}

/// Refuses other websites. A form there could sign a visitor in to an account of someone else. Browsers
/// name the page in Origin with every POST, and nothing but a browser has cookies to misuse.
pub(super) async fn own_pages(State(app): State<App>, request: Request, next: Next) -> Result<Response> {
    if let Some(origin) = request.headers().get(header::ORIGIN)
        && !app.config.allowed_origins.iter().any(|own| own.as_bytes() == origin.as_bytes())
    {
        return Err(forbidden("foreign_page", "forbidden"));
    }
    Ok(next.run(request).await)
}
