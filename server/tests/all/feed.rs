//! Every list of posts: what is in it, what must not be, and that the pages give each post once.

use serde_json::{Value, json};
use sqlx::PgPool;

use crate::{
    posts::{act, number, read, reply, run, undo, write},
    site::{Person, Site, post_id},
};

fn ids(list: &Value) -> Vec<i64> {
    list["data"].as_array().unwrap().iter().map(|post| post["id"].as_i64().unwrap()).collect()
}

async fn list(site: &Site, who: &Person, path: &str) -> Vec<i64> {
    ids(&site.get(path, who).await.ok())
}

/// All pages of a list, one after the other.
async fn pages(site: &Site, who: &Person, path: &str, limit: usize) -> Vec<i64> {
    let join = if path.contains('?') { '&' } else { '?' };
    let first = format!("{path}{join}limit={limit}");
    let mut next = first.clone();
    let mut all = Vec::new();
    for _ in 0..50 {
        let page = site.get(&next, who).await.ok();
        all.extend(ids(&page));
        let Some(cursor) = page["meta"]["next_cursor"].as_str() else { return all };
        next = format!("{first}&cursor={cursor}");
    }
    panic!("{path} never ends: {all:?}");
}

async fn hide_from_each_other(site: &Site, how: &str, viewer: &Person, author: &Person) {
    match how {
        "private" => {
            site.put("/api/user-settings/me", author, json!({ "is_private": true })).await.ok();
        }
        "blocks" => {
            site.post(&format!("/api/users/{}/block", author.id), viewer, Value::Null).await.ok();
        }
        "blocked" => {
            site.post(&format!("/api/users/{}/block", viewer.id), author, Value::Null).await.ok();
        }
        "muted" => {
            site.post(&format!("/api/users/{}/mute", author.id), viewer, Value::Null).await.ok();
        }
        _ => run(site, &format!("UPDATE users SET delete_after = 'infinity' WHERE user_id = {}", author.id)).await,
    }
}

#[sqlx::test(migrations = "./migrations")]
async fn no_list_shows_a_post_to_someone_who_must_not_see_it(db: PgPool) {
    let site = Site::new(db).await;
    let middle = site.student("middle").await;
    for how in ["private", "blocks", "blocked", "muted", "leaving"] {
        let viewer = site.student(&format!("viewer_{how}")).await;
        let author = site.student(&format!("author_{how}")).await;
        let post = post_id(&write(&site, &author, &[("content", &format!("needle {how}"))]).await.ok());
        let answer = post_id(&reply(&site, &author, post, &format!("needle answer {how}")).await.ok());
        let other = post_id(&reply(&site, &middle, post, &format!("needle below {how}")).await.ok());
        let quote_id = post.to_string();
        let words = format!("needle quote {how}");
        let quote = write(&site, &middle, &[("content", &words), ("quote_id", &quote_id)]).await;
        let quote = post_id(&quote.ok());
        act(&site, &middle, post, "repost").await.ok();
        for action in ["like", "bookmark"] {
            act(&site, &viewer, post, action).await.ok();
        }
        let paths = [
            "/api/threads".to_owned(),
            "/api/threads/following".to_owned(),
            format!("/api/explore/latest?q=needle+{how}"),
            format!("/api/explore/top?q={how}"),
            "/api/explore/latest?q=needle".to_owned(),
            format!("/api/threads/user/{}", middle.id),
            format!("/api/threads/user/{}/replies", middle.id),
            format!("/api/threads/user/{}/reposts", middle.id),
            "/api/likes".to_owned(),
            "/api/bookmarks".to_owned(),
        ];
        site.follow(&viewer, &middle).await;
        hide_from_each_other(&site, how, &viewer, &author).await;
        for path in &paths {
            let shown = list(&site, &viewer, path).await;
            for hidden in [post, answer, other] {
                assert!(!shown.contains(&hidden), "{how}: {path} shows {hidden}: {shown:?}");
            }
        }
        read(&site, &viewer, post).await.refused(404, "post_not_found");
        read(&site, &viewer, answer).await.refused(404, "post_not_found");
        // A quote of it stays, without what it quotes. Only a post that is gone is called deleted.
        let shown = read(&site, &viewer, quote).await.ok();
        assert_eq!(shown["quote"], json!({ "id": post }), "{how}");
        site.get(&format!("/api/threads/{post}/quotes"), &viewer).await.refused(404, "post_not_found");
        site.get(&format!("/api/threads/{post}/reactions"), &viewer).await.refused(404, "post_not_found");
        for action in ["like", "bookmark", "repost", "share/copy"] {
            act(&site, &viewer, post, action).await.refused(404, "post_not_found");
        }
        let why = site.get(&format!("/api/threads/{post}/chain"), &viewer).await;
        match how {
            "private" | "muted" => {
                assert_eq!(why.body["hidden"]["reason"], how, "{}", why.body);
                why.refused(403, "post_hidden");
            }
            _ => why.refused(404, "post_not_found"),
        }
    }
}

#[sqlx::test(migrations = "./migrations")]
async fn a_community_shows_its_posts_to_those_who_may_see_them(db: PgPool) {
    let site = Site::new(db).await;
    let author = site.student("author").await;
    let member = site.student("member").await;
    let banned = site.student("banned").await;
    run(
        &site,
        &format!(
            "INSERT INTO communities (community_id, user_id, name, visibility) VALUES
            (1, {0}, 'Open', 'PUBLIC'), (2, {0}, 'Closed', 'PRIVATE');
        INSERT INTO community_members (community_id, user_id) VALUES (1, {0}), (2, {0}), (2, {1});
        INSERT INTO community_bans (community_id, user_id) VALUES (1, {2});
        INSERT INTO threads (thread_id, user_id, community_id, content) VALUES
            (101, {0}, 1, 'needle open'), (102, {0}, 2, 'needle closed')",
            author.id, member.id, banned.id
        ),
    )
    .await;
    let profile = format!("/api/threads/user/{}", author.id);
    assert_eq!(list(&site, &member, &profile).await, [102, 101]);
    assert_eq!(list(&site, &banned, &profile).await, Vec::<i64>::new());
    assert_eq!(list(&site, &banned, "/api/explore/latest?q=needle").await, Vec::<i64>::new());
    reply(&site, &banned, 101, "re").await.refused(403, "banned");
    let why = site.get("/api/threads/101/chain", &banned).await;
    assert_eq!((&why.body["hidden"]["reason"], &why.body["hidden"]["community_id"]), (&json!("banned"), &json!(1)));
    run(&site, &format!("DELETE FROM community_members WHERE user_id = {}", member.id)).await;
    assert_eq!(list(&site, &member, &profile).await, [101]);
    let why = site.get("/api/threads/102/chain", &member).await;
    assert_eq!(why.body["hidden"]["reason"], "members", "{}", why.body);
    reply(&site, &member, 102, "re").await.refused(403, "members_only");
}

#[sqlx::test(migrations = "./migrations")]
async fn pages_give_every_post_once_also_when_new_ones_arrive(db: PgPool) {
    let site = Site::new(db).await;
    let ana = site.student("ana").await;
    let viewer = site.student("viewer").await;
    site.follow(&viewer, &ana).await;
    // Several at the same moment, so the id has to decide.
    run(
        &site,
        &format!(
            "INSERT INTO threads (thread_id, user_id, content, created_at, like_count)
        SELECT i, {}, 'needle', now() - (i / 3) * interval '1 minute', i % 4 FROM generate_series(1, 23) i;
        SELECT setval('threads_thread_id_seq', 1000)",
            ana.id
        ),
    )
    .await;
    run(
        &site,
        &format!(
            "INSERT INTO likes (user_id, thread_id, created_at) SELECT {0}, i, now() - (24 - i) * interval '1 second'
            FROM generate_series(1, 23) i;
        INSERT INTO bookmarks (user_id, thread_id, created_at) SELECT {0}, i, now() - i * interval '1 second'
            FROM generate_series(1, 23) i",
            viewer.id
        ),
    )
    .await;
    let every: Vec<i64> = (1..=23).collect();
    let sorted = |mut ids: Vec<i64>| {
        ids.sort();
        ids
    };
    for path in [
        "/api/threads/following".to_owned(),
        format!("/api/threads/user/{}", ana.id),
        "/api/explore/latest?q=needle".to_owned(),
        "/api/explore/top?q=needle".to_owned(),
        "/api/likes".to_owned(),
        "/api/bookmarks".to_owned(),
        "/api/threads".to_owned(),
    ] {
        assert_eq!(sorted(pages(&site, &viewer, &path, 5).await), every, "{path}");
    }
    // Liked and saved lists are in the order of the action.
    assert_eq!(list(&site, &viewer, "/api/likes?limit=3").await, [23, 22, 21]);
    assert_eq!(list(&site, &viewer, "/api/bookmarks?limit=3").await, [1, 2, 3]);

    let first = site.get("/api/threads/following?limit=5", &viewer).await.ok();
    site.write_post(&ana, "newer").await;
    let cursor = first["meta"]["next_cursor"].as_str().unwrap();
    let second = list(&site, &viewer, &format!("/api/threads/following?limit=5&cursor={cursor}")).await;
    assert!(second.iter().all(|id| !ids(&first).contains(id)));
    site.get("/api/threads/following?cursor=nonsense", &viewer).await.refused(400, "bad_request");
    for cursor in ["r.x.1", "nonsense", "z.0123456789ab.1"] {
        site.get(&format!("/api/threads?cursor={cursor}"), &viewer).await.refused(400, "bad_request");
    }
}

#[sqlx::test(migrations = "./migrations")]
async fn following_is_the_same_with_few_and_with_many_followed(db: PgPool) {
    let site = Site::new(db).await;
    let viewer = site.student("viewer").await;
    let ana = site.student("ana").await;
    let hidden = site.student("hidden").await;
    site.follow(&viewer, &ana).await;
    site.follow(&viewer, &hidden).await;
    // Most of the newest posts are hidden, so the first try does not fill the page.
    run(
        &site,
        &format!(
            "INSERT INTO threads (thread_id, user_id, content, created_at)
        SELECT i, CASE WHEN i <= 4 THEN {} ELSE {} END, 'x', now() - (100 - i) * interval '1 minute'
        FROM generate_series(1, 30) i;
        SELECT setval('threads_thread_id_seq', 1000)",
            ana.id, hidden.id
        ),
    )
    .await;
    site.post(&format!("/api/users/{}/mute", hidden.id), &viewer, Value::Null).await.ok();
    let few = pages(&site, &viewer, "/api/threads/following", 3).await;
    assert_eq!(few, [4, 3, 2, 1]);
    run(
        &site,
        &format!(
            "INSERT INTO users (user_id, email, password, user_name, name, role_id)
            SELECT 1000 + i, 'n' || i, '', 'n' || i, 'n', (SELECT role_id FROM users WHERE user_id = {0})
            FROM generate_series(1, 501) i;
        INSERT INTO follows (follower_id, following_id) SELECT {0}, 1000 + i FROM generate_series(1, 501) i",
            viewer.id
        ),
    )
    .await;
    assert_eq!(pages(&site, &viewer, "/api/threads/following", 3).await, few);
}

#[sqlx::test(migrations = "./migrations")]
async fn a_search_takes_the_words_as_they_are_and_narrows(db: PgPool) {
    let site = Site::new(db).await;
    let ana = site.student("ana").await;
    let bella = site.student("bella").await;
    let percent = site.write_post(&ana, "50% off").await;
    let fifty = site.write_post(&bella, "500 OFF").await;
    for path in ["/api/explore/latest", "/api/explore/top?q=%20"] {
        site.get(path, &ana).await.refused(400, "query_required");
    }
    assert_eq!(list(&site, &ana, "/api/explore/latest?q=50%25").await, [percent]);
    assert_eq!(list(&site, &ana, "/api/explore/latest?q=_").await, Vec::<i64>::new());
    assert_eq!(list(&site, &ana, "/api/explore/latest?q=off").await, [fifty, percent]);
    assert_eq!(list(&site, &ana, "/api/explore/latest?q=off&from=@BELLA").await, [fifty]);
    run(&site, &format!("UPDATE threads SET created_at = now() - interval '3 days' WHERE thread_id = {fifty}")).await;
    assert_eq!(list(&site, &ana, "/api/explore/latest?q=off&days=2").await, [percent]);
    run(&site, &format!("UPDATE users SET faculty_id = 2 WHERE user_id = {}", bella.id)).await;
    assert_eq!(list(&site, &ana, "/api/explore/latest?q=off&faculty=2").await, [fifty]);
    // Top is by reactions, not by time.
    act(&site, &bella, fifty, "like").await.ok();
    assert_eq!(list(&site, &ana, "/api/explore/top?q=of").await, [fifty, percent]);
}

#[sqlx::test(migrations = "./migrations")]
async fn the_faculty_list_is_for_that_faculty(db: PgPool) {
    let site = Site::new(db).await;
    let ana = site.student("ana").await;
    let bella = site.student("bella").await;
    run(&site, &format!("UPDATE users SET faculty_id = 1 WHERE user_id = {}", ana.id)).await;
    run(&site, &format!("UPDATE users SET faculty_id = 2 WHERE user_id = {}", bella.id)).await;
    let mine = site.write_post(&ana, "ours").await;
    site.write_post(&bella, "theirs").await;
    assert_eq!(list(&site, &ana, "/api/threads/faculty?faculty_id=1").await, [mine]);
    site.get("/api/threads/faculty?faculty_id=2", &ana).await.refused(403, "other_faculty");
}

#[sqlx::test(migrations = "./migrations")]
async fn quotes_and_reactions_of_a_post_show_only_who_the_viewer_may_see(db: PgPool) {
    let site = Site::new(db).await;
    let ana = site.student("ana").await;
    let viewer = site.student("viewer").await;
    let liker = site.student("liker").await;
    let both = site.student("both").await;
    let secret = site.student("secret").await;
    let post = site.write_post(&ana, "x").await;
    act(&site, &liker, post, "like").await.ok();
    act(&site, &both, post, "like").await.ok();
    act(&site, &secret, post, "like").await.ok();
    act(&site, &both, post, "repost").await.ok();
    let quote_id = post.to_string();
    let quote = post_id(&write(&site, &liker, &[("content", "q"), ("quote_id", &quote_id)]).await.ok());
    write(&site, &secret, &[("content", "q"), ("quote_id", &quote_id)]).await.ok();
    site.put("/api/user-settings/me", &secret, json!({ "is_private": true })).await.ok();
    assert_eq!(list(&site, &viewer, &format!("/api/threads/{post}/quotes")).await, [quote]);

    let who = async |viewer: &Person, query: &str| {
        let answer = site.get(&format!("/api/threads/{post}/reactions?{query}"), viewer).await.ok();
        let ids: Vec<i64> =
            answer["data"].as_array().unwrap().iter().map(|person| person["user_id"].as_i64().unwrap()).collect();
        (ids, answer)
    };
    let (ids, answer) = who(&viewer, "").await;
    assert_eq!(ids, [both.id, liker.id]);
    assert_eq!((&answer["data"][0]["liked"], &answer["data"][0]["reposted"]), (&json!(true), &json!(true)));
    assert_eq!(answer["meta"]["quotes"], 1);
    assert_eq!(who(&viewer, "kind=likes").await.0, [both.id, liker.id]);
    assert_eq!(who(&viewer, "kind=reposts").await.0, [both.id]);
    // The author got a notice about each of them.
    assert_eq!(who(&ana, "").await.0, [both.id, secret.id, liker.id]);
    let (first, answer) = who(&viewer, "limit=1").await;
    let cursor = answer["meta"]["next_cursor"].as_str().unwrap();
    let (second, answer) = who(&viewer, &format!("limit=1&cursor={cursor}")).await;
    assert_eq!((first, second), (vec![both.id], vec![liker.id]));
    let cursor = answer["meta"]["next_cursor"].as_str().unwrap();
    let (none, answer) = who(&viewer, &format!("limit=1&cursor={cursor}")).await;
    assert!(none.is_empty() && answer["meta"].get("next_cursor").is_none());
}

#[sqlx::test(migrations = "./migrations")]
async fn a_change_shows_in_the_next_list(db: PgPool) {
    let site = Site::new(db).await;
    let ana = site.student("ana").await;
    let bella = site.student("bella").await;
    let post = site.write_post(&ana, "before").await;
    let path = format!("/api/threads/user/{}", ana.id);
    let first = async || site.get(&path, &bella).await.ok()["data"][0].clone();
    assert_eq!(first().await["content"], "before");
    act(&site, &bella, post, "like").await.ok();
    assert_eq!(first().await["is_liked"], true);
    assert_eq!(first().await["stats"]["likes"], 1);
    undo(&site, &bella, post, "unlike").await.ok();
    assert_eq!(first().await["is_liked"], false);
    let permission = format!("/api/threads/{post}/reply-permission");
    site.patch(&permission, &ana, json!({ "reply_permission": "FOLLOWING" })).await.ok();
    assert_eq!(first().await["cannot_reply"], true);
    site.delete(&format!("/api/threads/{post}"), &ana).await.ok();
    assert_eq!(list(&site, &bella, &path).await, Vec::<i64>::new());
}

#[sqlx::test(migrations = "./migrations")]
async fn not_interested_and_seen_three_times_leave_for_you_for_the_end(db: PgPool) {
    let site = Site::new(db).await;
    let ana = site.student("ana").await;
    let viewer = site.student("viewer").await;
    let seen = site.write_post(&ana, "seen often").await;
    let unwanted = site.write_post(&ana, "unwanted").await;
    let plain = site.write_post(&ana, "plain").await;
    run(
        &site,
        &format!("INSERT INTO post_seen (user_id, thread_id, times, seconds) VALUES ({}, {seen}, 3, 9)", viewer.id),
    )
    .await;
    let hide = format!("/api/threads/{unwanted}/hide");
    act(&site, &viewer, unwanted, "hide").await.ok();
    assert_eq!(list(&site, &viewer, "/api/threads").await, [plain, seen], "seen ones end the feed");
    // Other lists still have it.
    assert_eq!(list(&site, &viewer, &format!("/api/threads/user/{}", ana.id)).await, [plain, unwanted, seen]);
    site.delete(&hide, &viewer).await.ok();
    assert_eq!(list(&site, &viewer, "/api/threads").await.len(), 3);
}

#[sqlx::test(migrations = "./migrations")]
async fn a_visit_of_for_you_keeps_its_order_and_gives_every_post_once(db: PgPool) {
    let site = Site::new(db).await;
    let viewer = site.student("viewer").await;
    let ana = site.student("ana").await;
    site.follow(&viewer, &ana).await;
    // Twelve to rank, and ten too old to rank.
    run(
        &site,
        &format!(
            "INSERT INTO threads (thread_id, user_id, content, like_count, created_at)
        SELECT i, {}, 'x', i % 5, now() - i * interval '1 minute' - (i > 12)::int * interval '400 days'
        FROM generate_series(1, 22) i;
        SELECT setval('threads_thread_id_seq', 1000)",
            ana.id
        ),
    )
    .await;
    let first = site.get("/api/threads?limit=5", &viewer).await.ok();
    assert_eq!(first["meta"]["last_id"], 22);
    let late = site.write_post(&ana, "late").await;
    let mut all = ids(&first);
    let mut cursor = first["meta"]["next_cursor"].as_str().map(str::to_owned);
    while let Some(next) = cursor {
        let page = site.get(&format!("/api/threads?limit=5&cursor={next}"), &viewer).await.ok();
        all.extend(ids(&page));
        cursor = page["meta"]["next_cursor"].as_str().map(str::to_owned);
        assert!(all.len() <= 23, "{all:?}");
    }
    let mut once = all.clone();
    once.sort();
    once.dedup();
    assert_eq!(once.len(), all.len(), "{all:?}");
    assert_eq!(once.iter().filter(|id| **id != late).count(), 22, "{all:?}");
    assert_eq!(list(&site, &viewer, "/api/threads?limit=50").await.len(), 23);
}

#[sqlx::test(migrations = "./migrations")]
async fn the_number_of_new_posts_counts_those_of_others_that_the_viewer_may_see(db: PgPool) {
    let site = Site::new(db).await;
    let viewer = site.student("viewer").await;
    let ana = site.student("ana").await;
    let muted = site.student("muted").await;
    site.post(&format!("/api/users/{}/mute", muted.id), &viewer, Value::Null).await.ok();
    let since = site.write_post(&ana, "old").await;
    site.write_post(&ana, "new").await;
    site.write_post(&viewer, "mine").await;
    site.write_post(&muted, "loud").await;
    reply(&site, &ana, since, "re").await.ok();
    let count = async |since: i64| {
        site.get(&format!("/api/threads/feed/new-count?since_id={since}"), &viewer).await.ok()["count"].clone()
    };
    assert_eq!(count(since).await, 1);
    run(
        &site,
        &format!(
            "INSERT INTO threads (thread_id, user_id, content) SELECT i, {}, 'x' FROM generate_series(1000, 1100) i",
            ana.id
        ),
    )
    .await;
    assert_eq!(count(999).await, 100);
    assert_eq!(number(&site, "SELECT count(*) FROM threads").await, 106);
}
