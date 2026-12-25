use super::*;
use crate::support::{Person, RedisSwitch, ids};
use futures_util::future::join_all;
use std::time::Instant;
use sunibgram::{features::posts, platform::cache::Cache};

/// What the cache holds for a key.
async fn copy(cache: &Cache, key: &str) -> Option<i64> {
    cache.look(&[key.to_owned()]).await.0.pop().unwrap()
}

/// Asks the database for 1, while `meanwhile` happens.
async fn slow_read(cache: &Cache, key: &str, meanwhile: impl Future<Output = ()>) {
    let read = async || {
        meanwhile.await;
        Ok::<i64, ()>(1)
    };
    cache.or_read(key, MINUTES, read).await.unwrap();
}

#[sqlx::test(migrations = "./migrations")]
async fn a_read_that_began_before_a_change_does_not_bring_the_old_value_back(db: PgPool) {
    let site = Site::new(db).await;
    let cache = &site.app.cache;
    slow_read(cache, "kept", async {}).await;
    assert_eq!(copy(cache, "kept").await, Some(1));
    cache.forget(&["kept"]).await;
    assert_eq!(copy(cache, "kept").await, None);

    slow_read(cache, "kept", cache.forget(&["kept"])).await;
    assert_eq!(copy(cache, "kept").await, None, "it read before the change");
    slow_read(cache, "kept", async {}).await;
    assert_eq!(copy(cache, "kept").await, Some(1), "a reader after the change may keep a copy at once");
}

#[sqlx::test(migrations = "./migrations")]
async fn a_list_that_was_read_during_a_change_is_not_found_after_it(db: PgPool) {
    let site = Site::new(db).await;
    let cache = &site.app.cache;
    let tags = ["people".to_owned(), "viewer".to_owned()];
    let ask = async |value: i64, meanwhile: &[String]| {
        let read = async || {
            if !meanwhile.is_empty() {
                cache.forget_tags(meanwhile).await;
            }
            Ok::<i64, ()>(value)
        };
        cache.tagged("list", &tags, MINUTES, read).await.unwrap()
    };
    assert_eq!(ask(1, &[]).await, 1);
    assert_eq!(ask(2, &[]).await, 1, "kept");
    cache.forget_tags(&tags[..1]).await;
    assert_eq!(ask(3, &tags[1..]).await, 3, "one of its tags changed");
    assert_eq!(ask(4, &[]).await, 4, "the other changed while it was read");
    assert_eq!(ask(5, &[]).await, 4);
}

#[sqlx::test(migrations = "./migrations")]
async fn a_change_while_redis_is_away_is_forgotten_when_it_is_back(db: PgPool) {
    let switch = RedisSwitch::new().await;
    let site = Site::with(db, |config| {
        let number = config.redis_addr.split_once('/').unwrap().1;
        config.redis_addr = format!("127.0.0.1:{}/{number}", switch.port);
    })
    .await;
    let sari = site.student("sari").await;
    let budi = site.student("budi").await;
    let post = site.write_post(&sari, "before").await;
    let read = async |who: &Person| site.get(&format!("/api/threads/{post}"), who).await.ok();
    assert_eq!(read(&budi).await["content"], "before");
    site.follow(&budi, &sari).await;

    switch.off();
    let changed =
        site.form(Method::PUT, &format!("/api/threads/{post}"), Some(&sari), &[("content", "after")], &[]).await;
    changed.ok();
    assert_eq!(read(&budi).await["content"], "after", "without Redis the database answers");
    switch.on();
    let back = Instant::now();
    while back.elapsed() < Duration::from_secs(5) {
        assert_eq!(read(&budi).await["content"], "after", "the old copy is still in Redis");
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    assert_eq!(posts::load(&site.app, &[post]).await.unwrap()[&post].content, "after");
    let key = format!("post:{post}");
    let kept: Option<Value> = site.app.cache.get(&key).await;
    assert_eq!(kept.expect("new copies are kept again")["content"], "after");
}

/// As when its machine is gone: nothing refuses the connection, it only never answers.
#[sqlx::test(migrations = "./migrations")]
async fn a_redis_that_never_answers_costs_one_short_wait(db: PgPool) {
    let silent = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let site = Site::with(db, |config| config.redis_addr = silent.local_addr().unwrap().to_string()).await;
    let cache = &site.app.cache;
    let start = Instant::now();
    join_all((0..20).map(|_| copy(cache, "x"))).await;
    assert!(start.elapsed() < Duration::from_secs(2), "{:?}", start.elapsed());

    let start = Instant::now();
    for _ in 0..1000 {
        assert_eq!(copy(cache, "x").await, None);
    }
    assert!(start.elapsed() < Duration::from_millis(500), "{:?}", start.elapsed());

    tokio::time::sleep(Duration::from_millis(1100)).await;
    let slow = join_all((0..50).map(async |_| {
        let start = Instant::now();
        copy(cache, "x").await;
        start.elapsed() > Duration::from_millis(500)
    }))
    .await;
    assert_eq!(slow.into_iter().filter(|slow| *slow).count(), 1, "one asks whether it is back");
}

#[sqlx::test(migrations = "./migrations")]
async fn a_person_who_leaves_before_the_answer_still_changes_everything(db: PgPool) {
    let site = Site::new(db).await;
    let sari = site.student("sari").await;
    let budi = site.student("budi").await;
    for wait in 0..30 {
        let post = site.write_post(&sari, "hello").await;
        let path = format!("/api/threads/{post}");
        site.get(&path, &sari).await.ok();
        let like = format!("{path}/like");
        let like = site.post(&like, &budi, Value::Null);
        let _ = tokio::time::timeout(Duration::from_micros(wait * 300), like).await;
        site.settled().await;
        let likes = site.number(&format!("SELECT count(*) FROM likes WHERE thread_id = {post}")).await;
        let shown = site.get(&path, &sari).await.ok();
        assert_eq!(shown["stats"]["likes"].as_i64(), Some(likes), "left after {wait}: {shown}");
    }
}

#[sqlx::test(migrations = "./migrations")]
async fn a_follow_shows_in_the_lists_of_both_people(db: PgPool) {
    let site = Site::new(db).await;
    let sari = site.student("sari").await;
    let budi = site.student("budi").await;
    let found = async |who, name: &str, what: &str| {
        let list = site.get(&format!("/api/explore/people?q={name}"), who).await.ok();
        list["data"][0][what].as_bool().unwrap()
    };
    let follow = format!("/api/users/{}/follow", budi.id);
    assert!(!found(&sari, "budi", "is_following").await && !found(&budi, "sari", "follows_you").await);
    site.post(&follow, &sari, json!({})).await.ok();
    assert!(found(&sari, "budi", "is_following").await && found(&budi, "sari", "follows_you").await);
    site.delete(&follow.replace("follow", "unfollow"), &sari).await.ok();
    assert!(!found(&sari, "budi", "is_following").await && !found(&budi, "sari", "follows_you").await);
}

#[sqlx::test(migrations = "./migrations")]
async fn after_many_changes_at_once_every_copy_equals_the_database(db: PgPool) {
    let site = Site::new(db).await;
    let mut people = Vec::new();
    for name in ["sari", "budi", "dewi", "agus"] {
        people.push(site.student(name).await);
    }
    let mut posts = Vec::new();
    for n in 0..6 {
        posts.push(site.write_post(&people[n % 4], "first").await);
    }
    let (site, people, posts) = (&site, &people, &posts);
    // Each of these does its own list of changes, and reads in between so that copies are made all the time.
    join_all((0..12usize).map(async |worker| {
        for step in 0..40usize {
            let dice = (worker * 31 + step * 17 + step * step * 7) % 97;
            let who = &people[dice % 4];
            let post = posts[dice % 6];
            let path = format!("/api/threads/{post}");
            match dice % 7 {
                0 => drop(site.post(&format!("{path}/like"), who, Value::Null).await.ok()),
                1 => drop(site.delete(&format!("{path}/unlike"), who).await.ok()),
                2 => drop(site.post(&format!("{path}/bookmark"), who, Value::Null).await.ok()),
                3 => drop(site.delete(&format!("{path}/unbookmark"), who).await.ok()),
                4 => {
                    let text = format!("{worker} wrote {step}");
                    let owner = &people[posts.iter().position(|id| *id == post).unwrap() % 4];
                    drop(site.form(Method::PUT, &path, Some(owner), &[("content", &text)], &[]).await.ok());
                }
                5 => drop(site.post(&format!("/api/users/{}/follow", people[(dice + 1) % 4].id), who, json!({})).await),
                _ => drop(site.delete(&format!("/api/users/{}/unfollow", people[(dice + 1) % 4].id), who).await),
            }
            site.get(&path, who).await.ok();
            site.get("/api/explore/people?q=a", who).await.ok();
        }
    }))
    .await;
    site.settled().await;
    // Follows between two others change how many people they have in common, and nobody waits for that number.
    let people_found = async |who| {
        let mut found = site.get("/api/explore/people?q=a", who).await.ok();
        for person in found["data"].as_array_mut().unwrap() {
            person.as_object_mut().unwrap().remove("mutual_count");
        }
        found
    };
    let see = async || {
        let mut seen = Vec::new();
        for who in people {
            for post in posts {
                let mut shown = site.get(&format!("/api/threads/{post}"), who).await.ok();
                shown.as_object_mut().unwrap().remove("time_ago");
                seen.push(shown);
            }
            seen.push(people_found(who).await);
        }
        seen
    };
    let copies = see().await;
    assert!(!ids(&copies[6]["data"], "userId").is_empty(), "{}", copies[6]);
    site.app.cache.clear_except(&["only-for-tests"]).await.unwrap();
    for (copy, now) in copies.iter().zip(see().await) {
        assert_eq!(*copy, now);
    }
}

#[sqlx::test(migrations = "./migrations")]
async fn a_key_is_set_once_and_a_counter_counts_everyone(db: PgPool) {
    let site = Site::new(db).await;
    let cache = &site.app.cache;
    assert!(cache.set_new("new", &1, MINUTES).await.unwrap());
    assert!(!cache.set_new("new", &2, MINUTES).await.unwrap());
    let counts = join_all((0..20).map(|_| cache.count("counter", 1, MINUTES))).await;
    let most = counts.into_iter().map(|count| count.unwrap().0).max();
    assert_eq!(most, Some(20));
}

#[sqlx::test(migrations = "./migrations")]
async fn a_long_shared_list_is_read_once_and_a_short_one_each_time(db: PgPool) {
    static READS: AtomicUsize = AtomicUsize::new(0);
    let site = Site::new(db).await;
    let ask = |key: &'static str, length: i64| {
        site.app.cache.shared_list(key, MINUTES, async move || {
            READS.fetch_add(1, Ordering::SeqCst);
            tokio::task::yield_now().await;
            Ok::<_, ()>((0..length).collect())
        })
    };
    let lists = join_all((0..10).map(|_| ask("long", 20))).await;
    assert!(lists.iter().all(|list| list.as_ref().unwrap().len() == 20));
    ask("long", 20).await.unwrap();
    assert_eq!(READS.load(Ordering::SeqCst), 1);
    ask("short", 19).await.unwrap();
    ask("short", 19).await.unwrap();
    assert_eq!(READS.load(Ordering::SeqCst), 3);
}
