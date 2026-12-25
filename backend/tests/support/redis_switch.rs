//! A Redis that a test can take away and bring back.

use tokio::{
    net::{TcpListener, TcpStream},
    sync::watch,
};

pub struct RedisSwitch {
    pub port: u16,
    on: watch::Sender<bool>,
}

impl RedisSwitch {
    /// Stands between a test server and the Redis of the tests.
    pub async fn new() -> Self {
        let real = std::env::var("TEST_REDIS_ADDR").unwrap_or_else(|_| "127.0.0.1:6379".into());
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        let (on, is_on) = watch::channel(true);
        tokio::spawn(async move {
            while let Ok((mut near, _)) = listener.accept().await {
                let mut is_on = is_on.clone();
                if !*is_on.borrow_and_update() {
                    continue;
                }
                let real = real.clone();
                tokio::spawn(async move {
                    let mut far = TcpStream::connect(real.as_str()).await.unwrap();
                    tokio::select! {
                        _ = tokio::io::copy_bidirectional(&mut near, &mut far) => {}
                        _ = is_on.changed() => {}
                    }
                });
            }
        });
        Self { port, on }
    }

    pub fn off(&self) {
        self.on.send_replace(false);
    }

    pub fn on(&self) {
        self.on.send_replace(true);
    }
}
