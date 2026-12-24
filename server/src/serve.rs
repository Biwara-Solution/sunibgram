//! Starting and stopping the server.

use std::{
    net::SocketAddr,
    sync::Arc,
    time::{Duration, Instant},
};

use axum::{
    Json, Router,
    body::Body,
    extract::{Request, State},
    http::{HeaderName, HeaderValue, Method, StatusCode, header},
    middleware::{from_fn, from_fn_with_state},
    response::{IntoResponse, Response},
    routing::get,
};
use hyper::body::Incoming;
use hyper_util::{
    rt::{TokioExecutor, TokioIo, TokioTimer},
    server::{conn::auto, graceful::GracefulShutdown},
};
use serde_json::json;
use tokio::{net::TcpListener, time::timeout};
use tokio_util::{sync::CancellationToken, task::TaskTracker};
use tower::ServiceExt;
use tower_http::{
    catch_panic::CatchPanicLayer,
    compression::CompressionLayer,
    cors::CorsLayer,
    services::{ServeDir, ServeFile},
    set_header::SetResponseHeaderLayer,
};

use crate::{
    JOBS,
    app::{App, Parts},
    core::{
        cache::Cache,
        config::Config,
        db,
        error::{internal, not_found},
        files::Files,
        http::{Numbers, uploads},
        jobs,
        live::Live,
        mail::Mail,
    },
    messages, seed,
};

/// How long a stopping server waits for requests, and then for notices and emails.
const FINISH: Duration = Duration::from_secs(20);

pub async fn run() -> Result<(), String> {
    let config = Config::from_env()?;
    db::migrate(&config.db).await?;
    let port = config.port;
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

    let listener = TcpListener::bind(address(port)).await.map_err(|error| format!("port {port}: {error}"))?;
    tracing::info!("listening on {}", listener.local_addr().map_err(|error| error.to_string())?);
    serve(listener, router(&app), &app.stopping, || app.live.close_all()).await;
    app.tasks.close();
    if timeout(FINISH, app.tasks.wait()).await.is_err() {
        tracing::warn!("stopped before all notices were sent");
    }
    Ok(())
}

/// In a container the server must listen for everyone. Outside of one, `HOST=127.0.0.1` keeps it private.
fn address(port: u16) -> SocketAddr {
    let host = std::env::var("HOST").ok().and_then(|host| host.parse().ok());
    SocketAddr::new(host.unwrap_or(std::net::Ipv4Addr::UNSPECIFIED.into()), port)
}

pub fn build(config: Config) -> Result<App, String> {
    let (write, read) = db::pools(&config.db);
    let cache = Cache::connect(&config).map_err(|error| format!("REDIS_ADDR: {error}"))?;
    Ok(App::new(Parts {
        files: Files::new(&config.storage),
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
    let site: Vec<HeaderValue> = app.config.allowed_origins.iter().filter_map(|origin| origin.parse().ok()).collect();

    let api = Router::new()
        .merge(crate::routes(app).with_state(app.clone()))
        .fallback(async || not_found("no_route", "not found"))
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
        .layer(CatchPanicLayer::custom(|crash: Box<dyn std::any::Any + Send>| {
            let text = crash.downcast_ref::<String>().map(String::as_str);
            let text = text.or_else(|| crash.downcast_ref::<&str>().copied()).unwrap_or("no reason");
            internal(format!("crash: {text}")).into_response()
        }))
        .layer(from_fn_with_state(numbers, Numbers::count));

    let router = Router::new()
        .nest("/api", api)
        .merge(messages::socket::routes().with_state(app.clone()))
        .route("/health", get(health).with_state(app.clone()));
    website(router, &app.config.web_dir)
        .layer(CompressionLayer::new())
        .layer(fixed(header::X_CONTENT_TYPE_OPTIONS, "nosniff"))
        .layer(fixed(header::X_FRAME_OPTIONS, "DENY"))
        .layer(fixed(header::REFERRER_POLICY, "strict-origin-when-cross-origin"))
        .layer(fixed(header::STRICT_TRANSPORT_SECURITY, "max-age=31536000; includeSubDomains; preload"))
}

fn fixed(name: HeaderName, value: &'static str) -> SetResponseHeaderLayer<HeaderValue> {
    SetResponseHeaderLayer::if_not_present(name, HeaderValue::from_static(value))
}

/// The built website. A page that is not a file is one that the app shows itself.
fn website(router: Router, folder: &str) -> Router {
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
    router
        .nest_service("/_app/immutable", kept)
        .fallback_service(Router::new().fallback_service(pages).layer(fixed(header::CACHE_CONTROL, "no-cache")))
}

/// 503 when this server cannot work, so the load balancer sends people elsewhere. Without Redis the app
/// is slower but works, so that is only reported, like jobs and emails that are late.
async fn health(State(app): State<App>, _: Request) -> Response {
    static STARTED: std::sync::LazyLock<Instant> = std::sync::LazyLock::new(Instant::now);
    let second = Duration::from_secs(2);
    let up = |up: bool, otherwise: &'static str| if up { "up" } else { otherwise };
    let works = async |pool| timeout(second, sqlx::query!("SELECT 1 AS one").fetch_one(pool)).await;
    let database = matches!(works(&app.write).await, Ok(Ok(_))) && matches!(works(&app.read).await, Ok(Ok(_)));
    let late = jobs::late(&app.read, JOBS, STARTED.elapsed(), chrono::Utc::now()).await;
    if let Ok(late) = &late
        && !late.is_empty()
    {
        tracing::warn!("late jobs: {late:?}");
    }
    let state = json!({
        "database": up(database, "down"),
        "cache": up(app.cache.ping().await.is_ok(), "down"),
        "jobs": up(late.is_ok_and(|late| late.is_empty()), "late"),
        // A few wait now and then. This many means that the mailbox does not take them.
        "email": up(app.mail.waiting().await.is_some_and(|waiting| waiting <= 50), "late"),
    });
    (if database { StatusCode::OK } else { StatusCode::SERVICE_UNAVAILABLE }, Json(state)).into_response()
}

async fn log_numbers(app: App, numbers: Numbers) {
    let mut minutes = tokio::time::interval(Duration::from_secs(60));
    loop {
        minutes.tick().await;
        if let Some(line) = numbers.line() {
            let (hits, misses) = app.cache.take_stats();
            let pool = |pool: &sqlx::PgPool| {
                format!("{} of {}", pool.size() as usize - pool.num_idle(), pool.options().get_max_connections())
            };
            tracing::info!(
                "{line}; cache found {hits} of {}; connections in use: read {}, write {}",
                hits + misses,
                pool(&app.read),
                pool(&app.write)
            );
        }
    }
}
