//! A whole server without a port: requests go straight to its router.

mod redis_switch;

pub use self::redis_switch::RedisSwitch;
use std::{
    collections::HashMap,
    net::SocketAddr,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicI64, Ordering},
    },
    time::Duration,
};

use axum::{
    Router,
    body::Body,
    extract::{Request, State},
    http::{Method, StatusCode, header},
    response::{IntoResponse, Response},
};
use bytes::Bytes;
use serde_json::Value;
use sqlx::PgPool;
use sunibgram::{
    app::{App, Parts, serve::router},
    features::auth::account::{NewAccount, add_account},
    platform::{
        cache::Cache,
        config::{Admin, Config, Database, Gifs, Mode, Payment, Smtp, Storage},
        files::Files,
        live::Live,
        mail::Mail,
        session,
    },
};
use tokio_util::{sync::CancellationToken, task::TaskTracker};
use tower::ServiceExt;

pub const ORIGIN: &str = "http://site.test";
/// Of every person that a test makes.
pub const PASSWORD: &str = "Secret-pass1";

pub struct Site {
    pub app: App,
    router: Router,
    /// What storage holds, by "bucket/name".
    pub stored: Stored,
    _redis: Number,
}

pub struct Person {
    pub id: i64,
    pub name: String,
    pub email: String,
    pub token: String,
    /// The value of the `sid` cookie.
    pub secret: String,
}

pub struct Answer {
    pub status: StatusCode,
    pub headers: axum::http::HeaderMap,
    pub body: Value,
}

impl Answer {
    /// The answer of a request that must work.
    #[track_caller]
    pub fn ok(self) -> Value {
        assert!(self.status.is_success(), "{}: {}", self.status, self.body);
        self.body
    }

    /// A request that must be refused in this way.
    #[track_caller]
    pub fn refused(self, status: u16, code: &str) {
        assert_eq!(
            (self.status.as_u16(), self.body["code"].as_str().unwrap_or_default()),
            (status, code),
            "{}",
            self.body
        );
    }
}

impl Site {
    pub async fn new(db: PgPool) -> Self {
        // Shown only for a test that fails.
        let _ = tracing_subscriber::fmt().with_test_writer().try_init();
        Self::with(db, |_| {}).await
    }

    /// The same with other settings.
    pub async fn with(db: PgPool, change: impl FnOnce(&mut Config)) -> Self {
        // Live events of all tests pass through one Redis, so no two tests have a person with the same id.
        static PEOPLE: AtomicI64 = AtomicI64::new(1);
        let first = PEOPLE.fetch_add(1, Ordering::Relaxed) * 1_000_000;
        sqlx::raw_sql(sqlx::AssertSqlSafe(format!("ALTER TABLE users ALTER COLUMN user_id RESTART WITH {first}")))
            .execute(&db)
            .await
            .unwrap();
        let redis = Number::take().await;
        let stored = Stored::default();
        let mut config = config(redis.address(), storage(stored.clone()).await);
        change(&mut config);
        let cache = Cache::connect(&config).unwrap();
        let app = App::new(Parts {
            files: Files::new(&config.storage, db.clone()),
            // Its worker does not run, so emails stay in Redis, where `emails` finds them.
            mail: Mail::new(&config.smtp, cache.clone()).unwrap(),
            live: Live::new(cache.clone()),
            tasks: TaskTracker::new(),
            stopping: CancellationToken::new(),
            config,
            write: db.clone(),
            read: db,
            cache,
        });
        Self { router: router(&app), app, stored, _redis: redis }
    }

    /// The emails that wait, oldest first: codes, then the others, then those to try again later.
    pub async fn emails(&self) -> Vec<Value> {
        let client = redis::Client::open(format!("redis://{}", self.app.config.redis_addr)).unwrap();
        let mut redis = client.get_multiplexed_async_connection().await.unwrap();
        let mut emails = Vec::new();
        for list in ["email:codes", "email:queue", "email:later"] {
            let waiting: Vec<String> =
                redis::cmd("LRANGE").arg(list).arg(0).arg(-1).query_async(&mut redis).await.unwrap();
            emails.extend(waiting.iter().map(|email| serde_json::from_str::<Value>(email).unwrap()));
        }
        emails
    }

    pub fn db(&self) -> &PgPool {
        &self.app.write
    }

    /// A signed-in student.
    pub async fn student(&self, name: &str) -> Person {
        self.person(name, "user").await
    }

    pub async fn admin(&self, name: &str) -> Person {
        self.person(name, session::ADMIN).await
    }

    async fn person(&self, name: &str, role: &str) -> Person {
        // Hashing is slow on purpose, so all tests share one hash.
        static HASH: tokio::sync::OnceCell<String> = tokio::sync::OnceCell::const_new();
        let password = HASH.get_or_init(async || session::hash_password(PASSWORD).await.unwrap()).await;
        let email = format!("{}@binus.ac.id", name.to_lowercase());
        let new =
            NewAccount { name, username: name, email: &email, password, role, onboarded: true, ..Default::default() };
        let mut db = self.db().acquire().await.unwrap();
        let id = add_account(&mut db, &new).await.unwrap();
        drop(db);
        let secret = session::new_secret();
        assert!(session::open(&self.app, id, &session::id_of(&secret)).await.unwrap());
        let answer = self.send(Method::POST, "/api/auth/refresh", None, Some(&secret), None).await.ok();
        let token = answer["access_token"].as_str().expect("a new session gives a token").to_owned();
        Person { id, name: name.to_owned(), email, token, secret }
    }

    pub async fn get(&self, path: &str, who: &Person) -> Answer {
        self.send(Method::GET, path, Some(&who.token), None, None).await
    }

    pub async fn post(&self, path: &str, who: &Person, body: Value) -> Answer {
        self.send(Method::POST, path, Some(&who.token), None, Some(body)).await
    }

    pub async fn put(&self, path: &str, who: &Person, body: Value) -> Answer {
        self.send(Method::PUT, path, Some(&who.token), None, Some(body)).await
    }

    pub async fn patch(&self, path: &str, who: &Person, body: Value) -> Answer {
        self.send(Method::PATCH, path, Some(&who.token), None, Some(body)).await
    }

    pub async fn delete(&self, path: &str, who: &Person) -> Answer {
        self.send(Method::DELETE, path, Some(&who.token), None, None).await
    }

    /// Any request with JSON or without a body. `cookie` is the secret of a session.
    pub async fn send(
        &self,
        method: Method,
        path: &str,
        token: Option<&str>,
        cookie: Option<&str>,
        body: Option<Value>,
    ) -> Answer {
        let mut request = Request::builder().method(method).uri(path).header(header::ORIGIN, ORIGIN);
        if let Some(token) = token {
            request = request.header(header::AUTHORIZATION, format!("Bearer {token}"));
        }
        if let Some(secret) = cookie {
            request = request.header(header::COOKIE, format!("sid={secret}"));
        }
        let body = match body {
            Some(body) => {
                request = request.header(header::CONTENT_TYPE, "application/json");
                Body::from(body.to_string())
            }
            None => Body::empty(),
        };
        self.ask(request.body(body).unwrap()).await
    }

    /// A form such as the app sends. Each file is its field, its name and its bytes.
    pub async fn form(
        &self,
        method: Method,
        path: &str,
        who: Option<&Person>,
        fields: &[(&str, &str)],
        files: &[(&str, &str, &[u8])],
    ) -> Answer {
        const LINE: &str = "a-line-between-parts";
        let mut body = Vec::new();
        for (name, value) in fields {
            body.extend(
                format!("--{LINE}\r\nContent-Disposition: form-data; name=\"{name}\"\r\n\r\n{value}\r\n").bytes(),
            );
        }
        for (name, file, bytes) in files {
            let start =
                format!("--{LINE}\r\nContent-Disposition: form-data; name=\"{name}\"; filename=\"{file}\"\r\n\r\n");
            body.extend(start.bytes().chain(bytes.iter().copied()).chain(*b"\r\n"));
        }
        body.extend(format!("--{LINE}--\r\n").bytes());
        let mut request = Request::builder()
            .method(method)
            .uri(path)
            .header(header::ORIGIN, ORIGIN)
            .header(header::CONTENT_LENGTH, body.len())
            .header(header::CONTENT_TYPE, format!("multipart/form-data; boundary={LINE}"));
        if let Some(who) = who {
            request = request.header(header::AUTHORIZATION, format!("Bearer {}", who.token));
        }
        self.ask(request.body(Body::from(body)).unwrap()).await
    }

    pub async fn ask(&self, mut request: Request) -> Answer {
        request.extensions_mut().insert(SocketAddr::from(([127, 0, 0, 1], 50000)));
        let answer = self.router.clone().oneshot(request).await.unwrap();
        let (parts, body) = answer.into_parts();
        let bytes = axum::body::to_bytes(body, usize::MAX).await.unwrap();
        let body = serde_json::from_slice(&bytes)
            .unwrap_or_else(|_| Value::String(String::from_utf8_lossy(&bytes).into_owned()));
        Answer { status: parts.status, headers: parts.headers, body }
    }

    /// Makes a post and returns its id.
    pub async fn write_post(&self, who: &Person, content: &str) -> i64 {
        let answer = self.form(Method::POST, "/api/threads", Some(who), &[("content", content)], &[]).await.ok();
        post_id(&answer)
    }

    pub async fn follow(&self, who: &Person, whom: &Person) {
        self.post(&format!("/api/users/{}/follow", whom.id), who, Value::Null).await.ok();
    }

    pub async fn block(&self, who: &Person, whom: &Person) {
        self.post(&format!("/api/users/{}/block", whom.id), who, Value::Null).await.ok();
    }

    /// Hides an account as when its owner asks to delete it, or an admin closes it.
    pub async fn leaves(&self, who: &Person) {
        self.run(&format!("UPDATE users SET delete_after = now() + interval '30 days' WHERE user_id = {}", who.id))
            .await;
        self.app.cache.forget(&[format!("person:{}", who.id)]).await;
        self.app.cache.forget_tags(&["people:found".to_owned()]).await;
    }

    /// SQL that prepares what no request can.
    pub async fn run(&self, sql: &str) {
        sqlx::raw_sql(sqlx::AssertSqlSafe(sql.to_owned())).execute(self.db()).await.unwrap();
    }

    /// One number from the database, to check what an answer does not show.
    pub async fn number(&self, sql: &str) -> i64 {
        sqlx::query_scalar(sqlx::AssertSqlSafe(sql.to_owned())).fetch_one(self.db()).await.unwrap()
    }

    /// Makes a community and returns its id. `visibility` is PUBLIC or PRIVATE.
    pub async fn community(&self, admin: &Person, name: &str, visibility: &str) -> i64 {
        let category: uuid::Uuid =
            sqlx::query_scalar("SELECT id FROM categories LIMIT 1").fetch_one(self.db()).await.unwrap();
        let category = category.to_string();
        let fields = [("name", name), ("category_id", category.as_str()), ("visibility", visibility)];
        let answer = self.form(Method::POST, "/api/communities", Some(admin), &fields, &[]).await.ok();
        answer["community_id"].as_i64().unwrap()
    }

    /// Joins a public community, or asks a private one whose admin lets them in.
    pub async fn join(&self, community: i64, admin: &Person, who: &Person) {
        let answer = self.post(&format!("/api/communities/{community}/join"), who, Value::Null).await;
        if answer.body["code"] == "community_private" {
            self.post(&format!("/api/communities/{community}/requests"), who, Value::Null).await.ok();
            let approve = format!("/api/communities/{community}/requests/{}/approve", who.id);
            self.post(&approve, admin, Value::Null).await.ok();
        } else {
            answer.ok();
        }
    }

    /// Waits for what goes on after an answer, such as notices.
    pub async fn settled(&self) {
        self.app.tasks.close();
        tokio::time::timeout(Duration::from_secs(10), self.app.tasks.wait())
            .await
            .expect("the work after an answer ends");
        self.app.tasks.reopen();
    }
}

/// The `field` of each entry of a list, such as the ids in `data`.
pub fn ids(list: &Value, field: &str) -> Vec<i64> {
    list.as_array()
        .unwrap_or_else(|| panic!("no list: {list}"))
        .iter()
        .map(|entry| entry[field].as_i64().unwrap())
        .collect()
}

/// The id in the answer to a new post.
pub fn post_id(answer: &Value) -> i64 {
    [&answer["thread_id"], &answer["id"], &answer["data"]["id"]]
        .into_iter()
        .find_map(Value::as_i64)
        .unwrap_or_else(|| panic!("no id in {answer}"))
}

/// A real photo of one colour, as a PNG.
pub fn photo() -> Vec<u8> {
    let mut bytes = std::io::Cursor::new(Vec::new());
    image::RgbImage::from_pixel(64, 48, image::Rgb([30, 90, 200]))
        .write_to(&mut bytes, image::ImageFormat::Png)
        .unwrap();
    bytes.into_inner()
}

fn config(redis_addr: String, storage: Storage) -> Config {
    Config {
        mode: Mode::Development,
        host: std::net::Ipv4Addr::LOCALHOST.into(),
        port: 0,
        db: Database {
            host: String::new(),
            port: 0,
            user: String::new(),
            password: String::new(),
            name: String::new(),
            ssl_mode: Default::default(),
            max_connections: 6,
        },
        redis_addr,
        redis_password: String::new(),
        jwt_secret: "a secret for tests".into(),
        otp_secret: "another secret for tests".into(),
        access_token_lasts: Duration::from_secs(60 * 60),
        session_lasts: Duration::from_secs(7 * 24 * 60 * 60),
        codes_per_day: 1800,
        chat_master_key: [7; 32],
        storage,
        smtp: Smtp {
            host: String::new(),
            port: 587,
            encrypted: false,
            username: String::new(),
            password: String::new(),
            from: String::new(),
        },
        payment: Payment { url: String::new(), api_key: String::new(), webhook_secret: String::new() },
        gifs: Gifs { url: String::new(), key: String::new() },
        allowed_origins: vec![ORIGIN.into()],
        trusted_proxies: Vec::new(),
        secure_cookie: false,
        web_dir: String::new(),
        admin: Admin { email: String::new(), password: String::new(), name: String::new(), username: String::new() },
        demo_password: None,
    }
}

// Storage ---------------------------------------------------------------------------------------

#[derive(Clone, Default)]
pub struct Stored {
    files: Arc<Mutex<HashMap<String, Bytes>>>,
    off: Arc<AtomicBool>,
}

impl Stored {
    /// Storage that is off refuses everything.
    pub fn turn_off(&self, off: bool) {
        self.off.store(off, Ordering::Relaxed);
    }

    /// The names in both buckets, sorted.
    pub fn names(&self) -> Vec<String> {
        let mut names: Vec<String> = self.files.lock().unwrap().keys().cloned().collect();
        names.sort();
        names
    }
}

/// Speaks the little of S3 that the server uses: save, read and delete one file.
async fn storage(stored: Stored) -> Storage {
    async fn answer(State(stored): State<Stored>, request: Request) -> Response {
        let name = request.uri().path().trim_start_matches('/').to_owned();
        let method = request.method().clone();
        let body = axum::body::to_bytes(request.into_body(), usize::MAX).await.unwrap();
        if stored.off.load(Ordering::Relaxed) {
            return StatusCode::FORBIDDEN.into_response();
        }
        let mut files = stored.files.lock().unwrap();
        match method {
            Method::PUT => {
                files.insert(name, body);
                StatusCode::OK.into_response()
            }
            Method::DELETE => {
                files.remove(&name);
                StatusCode::NO_CONTENT.into_response()
            }
            _ => files.get(&name).cloned().map_or(StatusCode::NOT_FOUND.into_response(), IntoResponse::into_response),
        }
    }
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = format!("http://{}", listener.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(listener, Router::new().fallback(answer).with_state(stored)).await });
    Storage {
        public_url: format!("{address}/media"),
        endpoint: Some(address),
        region: "test".into(),
        media_bucket: "media".into(),
        private_bucket: "private".into(),
        key_id: "test".into(),
        key: "test".into(),
    }
}

// Redis -----------------------------------------------------------------------------------------

/// One of the 16 databases of a Redis, while a test uses it.
struct Number(u8);

static FREE: Mutex<Option<Vec<u8>>> = Mutex::new(None);
/// Only a Redis that is empty or has this key is cleared.
const MARK: &str = "only-for-tests";

impl Number {
    fn address(&self) -> String {
        let server = std::env::var("TEST_REDIS_ADDR").unwrap_or_else(|_| "127.0.0.1:6399".into());
        format!("{server}/{}", self.0)
    }

    async fn take() -> Self {
        let number = loop {
            if let Some(number) = FREE.lock().unwrap().get_or_insert_with(|| (0..16).collect()).pop() {
                break Self(number);
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        };
        let client = redis::Client::open(format!("redis://{}", number.address())).unwrap();
        // Half a second is the normal wait, too short while the computer also builds something.
        let slow = Some(Duration::from_secs(20));
        let slow = redis::AsyncConnectionConfig::new().set_connection_timeout(slow).set_response_timeout(slow);
        let mut redis = client
            .get_multiplexed_async_connection_with_config(&slow)
            .await
            .expect("tests need Redis: set TEST_REDIS_ADDR");
        let (keys, marked): (i64, bool) =
            redis::pipe().cmd("DBSIZE").cmd("EXISTS").arg(MARK).query_async(&mut redis).await.unwrap();
        assert!(keys == 0 || marked, "this Redis holds other data: use an empty one");
        let _: () = redis::pipe().cmd("FLUSHDB").cmd("SET").arg(MARK).arg(1).query_async(&mut redis).await.unwrap();
        number
    }
}

impl Drop for Number {
    fn drop(&mut self) {
        if let Some(free) = FREE.lock().unwrap().as_mut() {
            free.push(self.0);
        }
    }
}
