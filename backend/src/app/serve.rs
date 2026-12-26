//! Starting and stopping the server.

use crate::{
    app::{
        App, Parts,
        health::{health, log_numbers},
        jobs::JOBS,
        routes::routes,
        seed,
        site::website,
    },
    features::{auth::export_account, messages},
    platform::{
        cache::Cache,
        config::Config,
        db,
        error::{internal, not_found},
        files::Files,
        http::{MOST_UPLOAD, Numbers, Places, finished, named, uploads},
        jobs,
        live::Live,
        mail::Mail,
    },
};
use axum::{
    Router,
    body::Body,
    extract::DefaultBodyLimit,
    http::{HeaderName, HeaderValue, Method, header},
    middleware::{from_fn, from_fn_with_state},
    response::IntoResponse,
    routing::get,
};
use hyper::body::Incoming;
use hyper_util::{
    rt::{TokioExecutor, TokioIo, TokioTimer},
    server::{conn::auto, graceful::GracefulShutdown},
};
use std::{net::SocketAddr, sync::Arc, time::Duration};
use tokio::{net::TcpListener, time::timeout};
use tokio_util::{sync::CancellationToken, task::TaskTracker};
use tower::ServiceExt;
use tower_http::{
    catch_panic::CatchPanicLayer, compression::CompressionLayer, cors::CorsLayer, set_header::SetResponseHeaderLayer,
};

/// How long a stopping server waits for requests, and then for notices and emails.
const FINISH: Duration = Duration::from_secs(20);

/// Far above what a healthy server has at once: 5,000 people cause about 50.
const PLACES: usize = 512;

pub async fn run() -> Result<(), String> {
    let config = Config::from_env()?;
    let payment_key = if config.payment.api_key.is_empty() { "not set" } else { "set" };
    tracing::info!("mode: {:?}, payment key: {payment_key}", config.mode);
    db::migrate(&config.db).await?;
    let address = SocketAddr::new(config.host, config.port);
    let app = build(config)?;
    seed::start(&app).await?;

    let live = app.live.clone();
    tokio::spawn(async move { live.listen().await });
    app.mail.start(&app.tasks, &app.stopping);
    jobs::start(&app, JOBS);
    let stop = app.stopping.clone();
    tokio::spawn(async move {
        asked_to_stop().await;
        tracing::info!("stopping: finishing the requests in progress");
        stop.cancel();
    });

    let listener = TcpListener::bind(address).await.map_err(|error| format!("{address}: {error}"))?;
    tracing::info!("listening on {}", listener.local_addr().map_err(|error| error.to_string())?);
    serve(listener, router(&app), &app.stopping, || app.live.close_all()).await;
    app.tasks.close();
    if timeout(FINISH, app.tasks.wait()).await.is_err() {
        tracing::warn!("stopped before all notices were sent");
    }
    Ok(())
}

/// Everything that the app has of one person, as JSON.
pub async fn export(email: &str) -> Result<String, String> {
    let app = build(Config::from_env()?)?;
    let copy = export_account::export(&app, email).await.map_err(|error| error.message)?;
    serde_json::to_string_pretty(&copy).map_err(|error| error.to_string())
}

pub fn build(config: Config) -> Result<App, String> {
    let (write, read) = db::pools(&config.db);
    let cache = Cache::connect(&config).map_err(|error| format!("REDIS_ADDR: {error}"))?;
    Ok(App::new(Parts {
        files: Files::new(&config.storage, write.clone()),
        mail: Mail::new(&config.smtp, cache.clone())?,
        live: Live::new(cache.clone()),
        tasks: TaskTracker::new(),
        stopping: CancellationToken::new(),
        config,
        write,
        read,
        cache,
    }))
}

async fn asked_to_stop() {
    #[cfg(unix)]
    {
        use tokio::signal::unix::{SignalKind, signal};
        let mut term = signal(SignalKind::terminate()).expect("a signal can be watched");
        tokio::select! {
            _ = tokio::signal::ctrl_c() => {}
            _ = term.recv() => {}
        }
    }
    #[cfg(not(unix))]
    let _ = tokio::signal::ctrl_c().await;
}

/// Answers requests until `stopping`, then lets the ones in progress finish.
async fn serve(listener: TcpListener, router: Router, stopping: &CancellationToken, stopped: impl FnOnce()) {
    let connections = GracefulShutdown::new();
    let mut builder = auto::Builder::new(TokioExecutor::new());
    // Someone who opens many connections and says nothing must not keep them.
    builder.http1().timer(TokioTimer::new()).header_read_timeout(Duration::from_secs(60));
    let builder = Arc::new(builder);
    loop {
        let (stream, visitor) = tokio::select! {
            () = stopping.cancelled() => break,
            accepted = listener.accept() => match accepted {
                Ok(accepted) => accepted,
                Err(error) => {
                    // Too many open files, most likely. It passes when connections close.
                    tracing::error!("a connection was not accepted: {error}");
                    tokio::time::sleep(Duration::from_millis(100)).await;
                    continue;
                }
            },
        };
        let _ = stream.set_nodelay(true);
        let router = router.clone();
        let service = hyper::service::service_fn(move |mut request: hyper::Request<Incoming>| {
            request.extensions_mut().insert(visitor);
            router.clone().oneshot(request.map(Body::new))
        });
        let (builder, watcher) = (builder.clone(), connections.watcher());
        tokio::spawn(async move {
            let connection = builder.serve_connection_with_upgrades(TokioIo::new(stream), service);
            // An error here is a visitor who went away.
            let _ = watcher.watch(connection.into_owned()).await;
        });
    }
    stopped();
    if timeout(FINISH, connections.shutdown()).await.is_err() {
        tracing::warn!("stopped before all requests were answered");
    }
}

pub fn router(app: &App) -> Router {
    let numbers = Numbers::default();
    tokio::spawn(log_numbers(app.clone(), numbers.clone()));
    let health = get(health).with_state((app.clone(), numbers.clone()));
    let site: Vec<HeaderValue> = app.config.allowed_origins.iter().filter_map(|origin| origin.parse().ok()).collect();

    let api = Router::new()
        .merge(routes(app).with_state(app.clone()))
        .layer(from_fn_with_state(app.clone(), finished))
        .layer(from_fn_with_state(Places::new(PLACES), Places::take))
        .fallback(async || not_found("no_route", "not found"))
        // Without this, axum stops at 2 MB.
        .layer(DefaultBodyLimit::max(MOST_UPLOAD as usize))
        .layer(from_fn(uploads))
        .layer(
            CorsLayer::new()
                .allow_origin(site)
                .allow_methods([Method::GET, Method::POST, Method::PUT, Method::PATCH, Method::DELETE])
                .allow_headers([
                    header::CONTENT_TYPE,
                    header::ACCEPT,
                    header::AUTHORIZATION,
                    HeaderName::from_static("idempotency-key"),
                ])
                .allow_credentials(true)
                .max_age(Duration::from_secs(2 * 60 * 60)),
        )
        .layer(fixed(header::CONTENT_SECURITY_POLICY, "default-src 'none'; frame-ancestors 'none'"))
        // Answers are for one person. No browser and no CDN may keep them.
        .layer(fixed(header::CACHE_CONTROL, "no-store"))
        .layer(CatchPanicLayer::custom(|crash: Box<dyn std::any::Any + Send>| {
            let text = crash.downcast_ref::<String>().map(String::as_str);
            let text = text.or_else(|| crash.downcast_ref::<&str>().copied()).unwrap_or("no reason");
            internal(format!("crash: {text}")).into_response()
        }))
        .layer(from_fn(named))
        .layer(from_fn_with_state(numbers, Numbers::count));

    let router =
        Router::new().nest("/api", api).merge(messages::live_routes().with_state(app.clone())).route("/health", health);
    website(router, &app.config.web_dir)
        .layer(CompressionLayer::new())
        .layer(fixed(header::X_CONTENT_TYPE_OPTIONS, "nosniff"))
        .layer(fixed(header::X_FRAME_OPTIONS, "DENY"))
        .layer(fixed(header::REFERRER_POLICY, "strict-origin-when-cross-origin"))
        .layer(fixed(header::STRICT_TRANSPORT_SECURITY, "max-age=31536000"))
}

pub fn fixed(name: HeaderName, value: &'static str) -> SetResponseHeaderLayer<HeaderValue> {
    SetResponseHeaderLayer::if_not_present(name, HeaderValue::from_static(value))
}
