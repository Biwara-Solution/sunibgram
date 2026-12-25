//! How many requests there were and how long they took.

use axum::{
    extract::{MatchedPath, Request, State},
    middleware::Next,
    response::Response,
};
use std::{
    collections::{HashMap, VecDeque},
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

const TIMES: [u64; 10] = [10, 25, 50, 100, 200, 300, 500, 1000, 3000, 10_000]; // milliseconds

/// Counts requests, for one line in the log every minute.
#[derive(Clone, Default)]
pub struct Numbers {
    now: Arc<Mutex<Counted>>,
    /// Requests, and those that failed, for each of the last five minutes.
    minutes: Arc<Mutex<VecDeque<(u64, u64)>>>,
}

#[derive(Default)]
struct Counted {
    requests: u64,
    failed: u64,
    within: [u64; TIMES.len() + 1],
    routes: HashMap<String, (u64, Duration)>,
}

impl Numbers {
    /// Whether more than 1 of 100 requests failed in the last minutes. A handful of requests says nothing.
    pub fn many_failed(&self) -> bool {
        let minutes = self.minutes.lock().unwrap();
        let (requests, failed) = minutes.iter().fold((0, 0), |sum, minute| (sum.0 + minute.0, sum.1 + minute.1));
        requests >= 100 && failed * 100 > requests
    }

    pub async fn count(State(numbers): State<Self>, request: Request, next: Next) -> Response {
        let start = Instant::now();
        let path = request.extensions().get::<MatchedPath>().map_or("other", MatchedPath::as_str);
        let route = format!("{} {path}", request.method());
        let answer = next.run(request).await;
        numbers.add(route, answer.status().as_u16(), start.elapsed());
        answer
    }

    fn add(&self, route: String, status: u16, took: Duration) {
        let mut counted = self.now.lock().unwrap();
        counted.requests += 1;
        counted.failed += u64::from(status >= 500);
        let slot = TIMES.iter().position(|limit| took <= Duration::from_millis(*limit)).unwrap_or(TIMES.len());
        counted.within[slot] += 1;
        let (requests, total) = counted.routes.entry(route).or_default();
        *requests += 1;
        *total += took;
    }

    /// Ends a minute and describes its requests. None when there were none.
    pub fn line(&self) -> Option<String> {
        let counted = std::mem::take(&mut *self.now.lock().unwrap());
        let mut minutes = self.minutes.lock().unwrap();
        minutes.push_back((counted.requests, counted.failed));
        if minutes.len() > 5 {
            minutes.pop_front();
        }
        drop(minutes);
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
        assert!(numbers.many_failed(), "5 of 100");
        numbers.add("GET /a".into(), 200, Duration::from_secs(20));
        assert_eq!(
            numbers.line().unwrap(),
            "last minute: 1 requests, 0 failed, 95 of 100 over 10000 ms, most time in GET /a (1 times, 20000 ms each)"
        );
        for _ in 0..4 {
            numbers.line();
        }
        assert!(!numbers.many_failed(), "the bad minute is over");
    }
}
