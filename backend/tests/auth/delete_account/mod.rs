use super::*;
use sunibgram::features::auth::delete_account;

#[sqlx::test(migrations = "./migrations")]
async fn a_leaving_account_is_hidden_at_once_and_a_login_keeps_it(db: PgPool) {
    let site = Site::new(db).await;
    let ana = site.student("ana").await;
    let bella = site.student("bella").await;
    let post = site.write_post(&ana, "still here").await;
    site.follow(&bella, &ana).await;
    let start = |who: &Person, password: &str| {
        let token = who.token.clone();
        let body = json!({ "password": password });
        let site = &site;
        async move { site.send(Method::DELETE, "/api/auth/account", Some(&token), Some("any"), Some(body)).await }
    };
    start(&ana, "Wrong-pass1").await.refused(400, "wrong_password");
    let answer = start(&ana, PASSWORD).await;
    assert!(set_cookie(&answer).contains("Max-Age=0"));
    answer.ok();
    let days: i64 = sqlx::query_scalar(
        "SELECT round(extract(epoch FROM delete_after - now()) / 86400)::bigint FROM users WHERE user_id = $1",
    )
    .bind(ana.id)
    .fetch_one(site.db())
    .await
    .unwrap();
    assert_eq!(days, 30);
    site.get("/api/user-settings/me", &ana).await.refused(401, "signed_out");
    site.get(&format!("/api/profile/{}", ana.id), &bella).await.refused(404, "user_not_found");
    site.get(&format!("/api/threads/{post}"), &bella).await.refused(404, "post_not_found");
    let followers = site.get(&format!("/api/follows/{}/following", bella.id), &bella).await.ok();
    assert_eq!(followers["data"].as_array().unwrap().len(), 0);
    assert!(site.emails().await.iter().any(|mail| mail["subject"] == "Your Sunibgram account will be deleted"));

    delete_account::delete_due(site.app.clone()).await.unwrap();
    assert_eq!(count(&site, "SELECT count(*) FROM users").await, 2, "not before its time");
    let back = login(&site, &ana.email, PASSWORD).await.ok();
    assert_eq!(back["kept"], true);
    assert_eq!(login(&site, &ana.email, PASSWORD).await.ok()["kept"], false);
    site.get(&format!("/api/threads/{post}"), &bella).await.ok();
    site.get(&format!("/api/profile/{}", ana.id), &bella).await.ok();
}

#[sqlx::test(migrations = "./migrations")]
async fn guessing_the_password_of_a_deletion_stops(db: PgPool) {
    let site = Site::new(db).await;
    let ana = site.student("ana").await;
    for _ in 0..5 {
        let body = json!({ "password": "Wrong-pass1" });
        site.send(Method::DELETE, "/api/auth/account", Some(&ana.token), None, Some(body))
            .await
            .refused(400, "wrong_password");
    }
    let body = json!({ "password": PASSWORD });
    site.send(Method::DELETE, "/api/auth/account", Some(&ana.token), None, Some(body)).await.refused(429, "too_many");
}

#[sqlx::test(migrations = "./migrations")]
async fn the_last_admin_stays_also_when_two_leave_at_once(db: PgPool) {
    let site = Site::new(db).await;
    let one = site.admin("one").await;
    let body = json!({ "password": PASSWORD });
    let leave = |who: &Person| {
        let token = who.token.clone();
        let (site, body) = (&site, body.clone());
        async move { site.send(Method::DELETE, "/api/auth/account", Some(&token), Some("any"), Some(body)).await }
    };
    leave(&one).await.refused(400, "only_admin");
    let two = site.admin("two").await;
    let (first, second) = tokio::join!(leave(&one), leave(&two));
    assert_eq!([first, second].iter().filter(|answer| answer.status.is_success()).count(), 1);
    assert_eq!(count(&site, "SELECT count(*) FROM users WHERE delete_after IS NULL").await, 1);
}

#[sqlx::test(migrations = "./migrations")]
async fn a_due_account_goes_with_everything_of_it_and_the_counts_of_others_go_down(db: PgPool) {
    let site = Site::new(db).await;
    let gone = site.student("gone").await;
    let ana = site.student("ana").await;
    let bella = site.student("bella").await;
    let picture = photo();
    let update = site.form(Method::PUT, "/api/profile/me", Some(&gone), &[], &[("avatar", "a.png", &picture)]).await;
    update.ok();
    let answer = site
        .form(Method::POST, "/api/threads", Some(&gone), &[("content", "mine")], &[("files", "p.png", &picture)])
        .await;
    let mine = post_id(&answer.ok());
    let theirs = post_id(
        &site
            .form(
                Method::POST,
                "/api/threads",
                Some(&ana),
                &[("content", "vote"), ("poll_options", "a"), ("poll_options", "b"), ("poll_duration_seconds", "3600")],
                &[],
            )
            .await
            .ok(),
    );
    let option: i64 =
        sqlx::query_scalar("SELECT min(option_id) FROM thread_poll_options").fetch_one(site.db()).await.unwrap();
    for who in [&gone, &bella] {
        for action in ["like", "bookmark", "repost"] {
            site.post(&format!("/api/threads/{theirs}/{action}"), who, Value::Null).await.ok();
        }
        site.post(&format!("/api/threads/{theirs}/poll/vote"), who, json!({ "option_id": option })).await.ok();
        site.form(
            Method::POST,
            "/api/threads",
            Some(who),
            &[("content", "re"), ("parent_id", &theirs.to_string())],
            &[],
        )
        .await
        .ok();
    }
    let answered = site
        .form(Method::POST, "/api/threads", Some(&ana), &[("content", "re"), ("parent_id", &mine.to_string())], &[])
        .await;
    let answered = post_id(&answered.ok());
    site.post(&format!("/api/threads/{mine}/repost"), &ana, Value::Null).await.ok();
    site.follow(&gone, &ana).await;
    site.follow(&ana, &gone).await;
    site.settled().await;
    // A community with others, one with nobody else, and a group of each kind.
    for sql in [
        "INSERT INTO communities (community_id, user_id, name, member_count) VALUES (1, $1, 'Shared', 3), (2, $1, 'Alone', 1)",
        "INSERT INTO community_members (community_id, user_id, role, joined_at, admin_since) VALUES
            (1, $1, 'ADMIN', now() - interval '9 days', now()), (1, $2, 'MEMBER', now() - interval '2 days', NULL),
            (1, $3, 'MEMBER', now() - interval '5 days', NULL), (2, $1, 'ADMIN', now(), now())",
        "INSERT INTO events (user_id, title, status, start_time, end_time, participant_count) VALUES
            ($2, 'Theirs', 'approved', now() + interval '9 days', now() + interval '10 days', 2),
            ($1, 'Mine', 'approved', now() + interval '9 days', now() + interval '10 days', 1)",
        "INSERT INTO event_participants (user_id, event_id) SELECT u, id FROM events, unnest(ARRAY[$1, $3]) u
            WHERE title = 'Theirs'",
        "INSERT INTO event_participants (user_id, event_id) SELECT $2, id FROM events WHERE title = 'Mine' AND $1 > 0",
        "INSERT INTO community_events (id, community_id, created_by_user_id, title, start_time, end_time, comment_count)
            VALUES (1, 1, $2, 'Meeting', now(), now() + interval '1 hour', 2)",
        "INSERT INTO community_event_comments (community_event_id, user_id, content) VALUES (1, $1, 'x'), (1, $2, 'x')",
        "INSERT INTO chat_rooms (room_id, type, name, member_count, encrypted_key) VALUES
            (1, 'group', 'Group', 3, 'k'), (2, 'group', 'Alone', 1, 'k')",
        "INSERT INTO chat_room_members (room_id, user_id) VALUES (1, $1), (1, $2), (1, $3), (2, $1)",
        "INSERT INTO chats (room_id, sender_id, message) VALUES (1, $1, 'x'), (1, $2, 'x')",
        "INSERT INTO verification_codes (email, code, type, expires_at)
            SELECT email, 'x', 'CHANGE_PASSWORD', now() FROM users WHERE user_id = $1",
    ] {
        let sql = sql
            .replace("$1", &gone.id.to_string())
            .replace("$2", &ana.id.to_string())
            .replace("$3", &bella.id.to_string());
        sqlx::raw_sql(sqlx::AssertSqlSafe(sql)).execute(site.db()).await.unwrap();
    }

    let body = json!({ "password": PASSWORD });
    site.send(Method::DELETE, "/api/auth/account", Some(&gone.token), None, Some(body)).await.ok();
    site.settled().await;
    let told = count(&site, "SELECT count(*) FROM notifications WHERE type = 'event_cancelled'").await;
    assert_eq!(told, 1, "who joined is told that the event is cancelled");
    let heir: i64 = sqlx::query_scalar(
        "SELECT user_id FROM community_members WHERE community_id = 1 AND role = 'ADMIN' AND user_id <> $1",
    )
    .bind(gone.id)
    .fetch_one(site.db())
    .await
    .unwrap();
    assert_eq!(heir, bella.id, "the longest member gets the community");

    sqlx::query("UPDATE users SET delete_after = now() - interval '1 minute' WHERE user_id = $1")
        .bind(gone.id)
        .execute(site.db())
        .await
        .unwrap();
    assert!(!keep_account::keep(&site.app, gone.id).await.unwrap(), "too late to come back");
    login(&site, &gone.email, PASSWORD).await.refused(401, "wrong_login");
    for _ in 0..2 {
        delete_account::delete_due(site.app.clone()).await.unwrap();
    }

    let checks: [(&str, &str, i64); 23] = [
        ("accounts", "SELECT count(*) FROM users", 2),
        ("likes", "SELECT like_count::bigint FROM threads WHERE content = 'vote'", 1),
        ("saves", "SELECT bookmark_count::bigint FROM threads WHERE content = 'vote'", 1),
        ("reposts", "SELECT repost_count::bigint FROM threads WHERE content = 'vote'", 1),
        ("replies", "SELECT comment_count::bigint FROM threads WHERE content = 'vote'", 1),
        ("votes for the option", "SELECT sum(vote_count)::bigint FROM thread_poll_options", 1),
        ("votes of the poll", "SELECT total_votes::bigint FROM thread_polls", 1),
        ("followers", "SELECT sum(follower_count)::bigint FROM users", 0),
        ("following", "SELECT sum(following_count)::bigint FROM users", 0),
        ("members", "SELECT member_count::bigint FROM communities WHERE name = 'Shared'", 2),
        ("empty communities", "SELECT count(*) FROM communities WHERE name = 'Alone'", 0),
        ("events of the person", "SELECT count(*) FROM events WHERE title = 'Mine'", 0),
        ("going to other events", "SELECT participant_count::bigint FROM events", 1),
        ("people in the group", "SELECT member_count::bigint FROM chat_rooms WHERE name = 'Group'", 2),
        ("empty groups", "SELECT count(*) FROM chat_rooms WHERE name = 'Alone'", 0),
        ("messages", "SELECT count(*) FROM chats", 1),
        ("codes", "SELECT count(*) FROM verification_codes", 0),
        ("sessions", "SELECT count(*) FROM sessions", 2),
        ("posts of the person", "SELECT count(*) FROM threads WHERE content = 'mine'", 0),
        ("reposts of those posts", "SELECT count(*) FROM threads WHERE type = 'REPOST'", 1),
        ("likes rows", "SELECT count(*) FROM likes", 1),
        ("saved rows", "SELECT count(*) FROM bookmarks", 1),
        ("poll rows", "SELECT count(*) FROM thread_poll_votes", 1),
    ];
    let mut wrong = Vec::new();
    for (what, sql, want) in checks {
        let got: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(sql)).fetch_one(site.db()).await.unwrap();
        if got != want {
            wrong.push(format!("{what}: {got}, want {want}"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:?}");
    let drift: Vec<String> = sqlx::query_scalar(crate::database::DRIFT).fetch_all(site.db()).await.unwrap();
    assert!(drift.is_empty(), "{drift:?}");
    let kept: i64 = sqlx::query_scalar("SELECT count(*) FROM threads WHERE thread_id = $1")
        .bind(answered)
        .fetch_one(site.db())
        .await
        .unwrap();
    assert_eq!(kept, 1, "answers by others stay");

    assert!(!site.stored.names().is_empty());
    files::delete_waiting(site.app.clone()).await.unwrap();
    assert!(site.stored.names().is_empty(), "{:?}", site.stored.names());
    assert_eq!(count(&site, "SELECT count(*) FROM deleted_files").await, 0);
    assert!(site.emails().await.iter().any(|mail| mail["subject"] == "Your Sunibgram account is deleted"));
    // The email and the username are free again.
    send_code(&site, &gone.email, "REGISTER").await.ok();
    let free = site.send(Method::GET, "/api/auth/username-available?username=gone", None, None, None).await.ok();
    assert_eq!(free["available"], true);
}

#[sqlx::test(migrations = "./migrations")]
async fn nobody_is_deleted_or_hidden_without_an_email(db: PgPool) {
    let switch = crate::support::RedisSwitch::new().await;
    let site = Site::with(db, |config| {
        let number = config.redis_addr.split_once('/').unwrap().1;
        config.redis_addr = format!("127.0.0.1:{}/{number}", switch.port);
    })
    .await;
    let (admin, ana) = (site.admin("boss").await, site.student("ana").await);
    let close = async || sunibgram::features::auth::close_account::close(&site.app, admin.id, ana.id, "spam").await;
    switch.off();
    assert!(close().await.is_err());
    assert_eq!(
        count(&site, "SELECT count(*) FROM users WHERE delete_after IS NOT NULL OR closed_at IS NOT NULL").await,
        0
    );
    site.run(&format!("UPDATE users SET delete_after = now() - interval '1 minute' WHERE user_id = {}", ana.id)).await;
    assert!(delete_account::delete_due(site.app.clone()).await.is_err());
    assert_eq!(count(&site, "SELECT count(*) FROM users").await, 2, "the job tries again");
}
