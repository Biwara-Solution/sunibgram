use axum::{body::Body, extract::Request, http::Method, http::header};
use futures_util::future::join_all;
use serde_json::{Value, json};
use sqlx::PgPool;

use crate::site::{Answer, ORIGIN, Person, Site, ids, photo};

async fn private(site: &Site, who: &Person, other: &Person) -> i64 {
    let answer = site.post("/api/chats/rooms/private", who, json!({ "target_user_id": other.id })).await.ok();
    answer["room_id"].as_i64().unwrap()
}

async fn group(site: &Site, who: &Person, members: &[i64]) -> Answer {
    site.post("/api/chats/rooms/group", who, json!({ "name": "Study", "member_ids": members })).await
}

async fn made_group(site: &Site, who: &Person, members: &[&Person]) -> i64 {
    let members: Vec<i64> = members.iter().map(|member| member.id).collect();
    group(site, who, &members).await.ok()["room_id"].as_i64().unwrap()
}

async fn add(site: &Site, room: i64, who: &Person, members: &[i64]) -> Answer {
    site.post(&format!("/api/chats/rooms/{room}/members"), who, json!({ "user_ids": members })).await
}

async fn send_form(
    site: &Site,
    room: i64,
    who: &Person,
    fields: &[(&str, &str)],
    files: &[(&str, &str, &[u8])],
) -> Answer {
    site.form(Method::POST, &format!("/api/chats/rooms/{room}/messages"), Some(who), fields, files).await
}

async fn say(site: &Site, room: i64, who: &Person, message: &str) -> i64 {
    let answer = send_form(site, room, who, &[("message", message)], &[]).await.ok();
    answer["data"]["chat_id"].as_i64().unwrap()
}

async fn messages(site: &Site, room: i64, who: &Person) -> Value {
    site.get(&format!("/api/chats/rooms/{room}/messages"), who).await.ok()
}

async fn read(site: &Site, room: i64, who: &Person, chat: i64) -> Answer {
    site.post("/api/chats/messages/read", who, json!({ "room_id": room, "chat_id": chat })).await
}

async fn react(site: &Site, chat: i64, who: &Person, emoji: &str) -> Answer {
    site.post(&format!("/api/chats/messages/{chat}/reactions"), who, json!({ "emoji": emoji })).await
}

async fn edit(site: &Site, chat: i64, who: &Person, message: &str) -> Answer {
    site.patch(&format!("/api/chats/messages/{chat}"), who, json!({ "message": message })).await
}

async fn unread(site: &Site, who: &Person) -> (Vec<i64>, Vec<i64>) {
    let answer = site.get("/api/chats/unread", who).await.ok();
    let numbers = |name: &str| {
        let mut rooms: Vec<i64> = answer[name].as_array().unwrap().iter().filter_map(Value::as_i64).collect();
        rooms.sort();
        rooms
    };
    (numbers("unread"), numbers("muted"))
}

async fn members_are_counted(site: &Site, room: i64) -> i64 {
    let rows = site.number(&format!("SELECT count(*) FROM chat_room_members WHERE room_id = {room}")).await;
    let counted = site.number(&format!("SELECT member_count::bigint FROM chat_rooms WHERE room_id = {room}")).await;
    assert_eq!(counted, rows);
    rows
}

#[sqlx::test(migrations = "./migrations")]
async fn two_people_share_one_private_room(db: PgPool) {
    let site = Site::new(db).await;
    let (one, two) = (site.student("one").await, site.student("two").await);
    let answers = join_all((0..8).map(|turn| {
        let (who, other) = if turn % 2 == 0 { (&one, &two) } else { (&two, &one) };
        private(&site, who, other)
    }))
    .await;
    assert!(answers.iter().all(|room| *room == answers[0]), "{answers:?}");
    assert_eq!(site.number("SELECT count(*) FROM chat_rooms").await, 1);
    assert_eq!(members_are_counted(&site, answers[0]).await, 2);

    let path = "/api/chats/rooms/private";
    site.post(path, &one, json!({ "target_user_id": one.id })).await.refused(400, "chat_self");
    site.post(path, &one, json!({ "target_user_id": 999_999_999 })).await.refused(404, "user_not_found");
    let gone = site.student("gone").await;
    site.leaves(&gone).await;
    site.post(path, &one, json!({ "target_user_id": gone.id })).await.refused(404, "user_not_found");
}

#[sqlx::test(migrations = "./migrations")]
async fn a_group_never_has_more_than_a_hundred(db: PgPool) {
    let site = Site::new(db).await;
    let owner = site.student("owner").await;
    site.run(
        "INSERT INTO users (name, user_name, email, password, role_id)
        SELECT 'p' || n, 'p' || n, 'p' || n || '@binus.ac.id', 'x', (SELECT role_id FROM roles WHERE name = 'user')
        FROM generate_series(1, 103) AS n",
    )
    .await;
    let people: Vec<i64> = sqlx::query_scalar("SELECT user_id FROM users WHERE password = 'x' ORDER BY user_id")
        .fetch_all(site.db())
        .await
        .unwrap();

    group(&site, &owner, &people[..100]).await.refused(400, "group_full");
    // The person who makes it, twice in the list or not, is one of the hundred.
    let mut first = people[..97].to_vec();
    first.extend([owner.id, people[0]]);
    let room = group(&site, &owner, &first).await.ok()["room_id"].as_i64().unwrap();
    assert_eq!(members_are_counted(&site, room).await, 98);

    let (a, b) = tokio::join!(add(&site, room, &owner, &people[97..99]), add(&site, room, &owner, &people[99..101]));
    assert_ne!(a.status.is_success(), b.status.is_success(), "{} and {}", a.body, b.body);
    assert_eq!(members_are_counted(&site, room).await, 100);
    add(&site, room, &owner, &people[102..103]).await.refused(400, "group_full");
    let again = add(&site, room, &owner, &people[..1]).await.ok();
    assert_eq!(again["already_members"], json!([people[0]]));
    assert_eq!(members_are_counted(&site, room).await, 100);
}

#[sqlx::test(migrations = "./migrations")]
async fn whoever_has_been_in_a_group_longest_runs_it(db: PgPool) {
    let site = Site::new(db).await;
    let (early, second, creator) =
        (site.student("early").await, site.student("second").await, site.student("creator").await);
    let late = site.student("late").await;
    let outsider = site.student("outsider").await;
    // The one who makes it has the highest id and still owns it.
    let room = made_group(&site, &creator, &[&second]).await;
    add(&site, room, &second, &[early.id]).await.ok();
    add(&site, room, &second, &[late.id]).await.ok();
    let at = format!("/api/chats/rooms/{room}");
    let member = |who: &Person| format!("{at}/members/{}", who.id);
    let owns = async |who| site.get(&at, who).await.ok()["is_owner"] == true;

    assert!(owns(&creator).await);
    assert!(!owns(&second).await);
    site.delete(&member(&early), &second).await.refused(403, "not_owner");
    site.delete(&at, &second).await.refused(403, "not_owner");
    site.delete(&member(&creator), &creator).await.refused(403, "not_owner");
    site.delete(&member(&early), &outsider).await.refused(403, "not_a_member");
    add(&site, room, &outsider, &[outsider.id]).await.refused(403, "not_a_member");
    site.get(&format!("{at}/members"), &outsider).await.refused(403, "not_a_member");

    site.delete(&format!("{at}/leave"), &creator).await.ok();
    assert!(owns(&second).await, "the next one who joined, whatever the ids are");
    assert!(!owns(&early).await);
    site.delete(&member(&late), &second).await.ok();
    site.get(&at, &late).await.refused(404, "room_not_found");
    site.leaves(&second).await;
    assert!(owns(&early).await);

    site.delete(&format!("{at}/leave"), &early).await.ok();
    assert_eq!(members_are_counted(&site, room).await, 1);
    // The last one who leaves takes the room along.
    site.run(&format!("UPDATE users SET delete_after = NULL WHERE user_id = {}", second.id)).await;
    site.delete(&format!("{at}/leave"), &second).await.ok();
    assert_eq!(site.number("SELECT count(*) FROM chat_rooms").await, 0);
}

#[sqlx::test(migrations = "./migrations")]
async fn a_block_ends_every_way_to_reach_the_other_but_taking_back(db: PgPool) {
    let site = Site::new(db).await;
    let (one, two) = (site.student("one").await, site.student("two").await);
    for (blocker, blocked) in [(&one, &two), (&two, &one)] {
        let room = private(&site, &one, &two).await;
        let mine = say(&site, room, &one, "from one").await;
        let theirs = say(&site, room, &two, "from two").await;
        react(&site, theirs, &one, "👍").await.ok();
        site.block(blocker, blocked).await;

        send_form(&site, room, &one, &[("message", "hello")], &[]).await.refused(403, "blocked");
        send_form(&site, room, &two, &[("message", "hello")], &[]).await.refused(403, "blocked");
        edit(&site, mine, &one, "changed").await.refused(403, "blocked");
        react(&site, theirs, &one, "🎉").await.refused(403, "blocked");
        site.delete(&format!("/api/chats/messages/{theirs}/reactions/%F0%9F%91%8D"), &one)
            .await
            .refused(403, "blocked");
        read(&site, room, &one, theirs).await.refused(403, "blocked");
        site.post("/api/chats/rooms/private", &one, json!({ "target_user_id": two.id })).await.refused(403, "blocked");
        group(&site, &one, &[two.id]).await.refused(403, "blocked");
        let own = made_group(&site, &one, &[]).await;
        add(&site, own, &one, &[two.id]).await.refused(403, "blocked");
        for who in [&one, &two] {
            let rooms = ids(&site.get("/api/chats/rooms", who).await.ok()["data"], "room_id");
            assert!(!rooms.contains(&room));
            assert!(!unread(&site, who).await.0.contains(&room));
        }
        site.delete(&format!("/api/chats/messages/{mine}"), &one).await.ok();
        site.delete(&format!("/api/users/{}/unblock", blocked.id), blocker).await.ok();
    }
}

#[sqlx::test(migrations = "./migrations")]
async fn someone_removed_from_a_group_can_only_take_back_their_words(db: PgPool) {
    let site = Site::new(db).await;
    let (owner, gone) = (site.student("owner").await, site.student("gone").await);
    let room = made_group(&site, &owner, &[&gone]).await;
    let theirs = say(&site, room, &owner, "hi").await;
    let mine = say(&site, room, &gone, "bye").await;
    site.delete(&format!("/api/chats/rooms/{room}/members/{}", gone.id), &owner).await.ok();

    site.get(&format!("/api/chats/rooms/{room}/messages"), &gone).await.refused(403, "not_a_member");
    send_form(&site, room, &gone, &[("message", "hello")], &[]).await.refused(403, "not_a_member");
    edit(&site, mine, &gone, "changed").await.refused(403, "not_a_member");
    react(&site, theirs, &gone, "👍").await.refused(403, "not_a_member");
    read(&site, room, &gone, theirs).await.refused(403, "not_a_member");
    site.post(&format!("/api/chats/rooms/{room}/mute"), &gone, Value::Null).await.refused(403, "not_a_member");
    site.delete(&format!("/api/chats/messages/{theirs}"), &gone).await.refused(403, "not_sender");
    site.delete(&format!("/api/chats/messages/{mine}"), &gone).await.ok();
    assert!(messages(&site, room, &owner).await["data"][0].get("message").is_none());
}

#[sqlx::test(migrations = "./migrations")]
async fn a_reply_quotes_only_a_message_of_the_same_room(db: PgPool) {
    let site = Site::new(db).await;
    let (one, two, three) = (site.student("one").await, site.student("two").await, site.student("three").await);
    let room = private(&site, &one, &two).await;
    let other = private(&site, &one, &three).await;
    let secret = say(&site, other, &three, "a secret").await;
    let here = say(&site, room, &two, "here").await;

    send_form(&site, room, &one, &[("message", "x"), ("reply_to_id", &secret.to_string())], &[])
        .await
        .refused(404, "message_not_found");
    let sent = send_form(&site, room, &one, &[("message", "yes"), ("reply_to_id", &here.to_string())], &[]).await.ok();
    assert_eq!(sent["data"]["reply_to"]["message"], "here");
    site.delete(&format!("/api/chats/messages/{here}"), &two).await.ok();
    let shown = messages(&site, room, &one).await;
    assert_eq!(shown["data"][0]["reply_to"]["deleted"], true);
    assert!(shown["data"][0]["reply_to"].get("message").is_none());
    send_form(&site, room, &one, &[("message", "x"), ("reply_to_id", &here.to_string())], &[])
        .await
        .refused(404, "message_not_found");
}

#[sqlx::test(migrations = "./migrations")]
async fn a_message_has_limits_and_only_its_sender_changes_it(db: PgPool) {
    let site = Site::new(db).await;
    let (one, two, three) = (site.student("one").await, site.student("two").await, site.student("three").await);
    let room = private(&site, &one, &two).await;
    let chat = say(&site, room, &one, "  first  ").await;
    let picture = photo();

    send_form(&site, room, &one, &[("message", "  ")], &[]).await.refused(400, "message_empty");
    send_form(&site, room, &one, &[("message", &"a".repeat(5001))], &[]).await.refused(400, "message_too_long");
    send_form(&site, room, &one, &[("gif_url", "https://evil.com/a.gif")], &[]).await.refused(400, "bad_gif");
    let five: Vec<(&str, &str, &[u8])> = (0..5).map(|_| ("files", "a.png", picture.as_slice())).collect();
    send_form(&site, room, &one, &[], &five).await.refused(400, "too_many_files");
    send_form(&site, room, &three, &[("message", "x")], &five[..1]).await.refused(403, "not_a_member");
    assert!(site.stored.names().is_empty(), "{:?}", site.stored.names());

    assert_eq!(messages(&site, room, &two).await["data"][0]["message"], "first");
    edit(&site, chat, &two, "not mine").await.refused(403, "not_sender");
    edit(&site, chat, &one, " ").await.refused(400, "message_empty");
    edit(&site, chat, &one, "better").await.ok();
    let shown = messages(&site, room, &two).await;
    assert_eq!((&shown["data"][0]["message"], &shown["data"][0]["is_edited"]), (&json!("better"), &json!(true)));
    site.delete(&format!("/api/chats/messages/{chat}"), &two).await.refused(403, "not_sender");
    let stored: String = sqlx::query_scalar("SELECT message FROM chats").fetch_one(site.db()).await.unwrap();
    assert!(!stored.contains("better"), "the text is encrypted");
}

#[sqlx::test(migrations = "./migrations")]
async fn taking_a_message_back_removes_its_files_and_reactions(db: PgPool) {
    let site = Site::new(db).await;
    let (one, two) = (site.student("one").await, site.student("two").await);
    let room = private(&site, &one, &two).await;
    let picture = photo();
    let sent = send_form(&site, room, &one, &[("message", "look")], &[("files", "a.png", &picture)]).await.ok();
    let chat = sent["data"]["chat_id"].as_i64().unwrap();
    assert!(site.stored.names().iter().all(|name| name.starts_with("private/chat/")), "{:?}", site.stored.names());
    react(&site, chat, &two, "👍").await.ok();
    react(&site, chat, &two, "👍").await.ok();
    react(&site, chat, &one, "👍").await.ok();
    react(&site, chat, &one, &"a".repeat(33)).await.refused(400, "emoji_too_long");
    let shown = messages(&site, room, &one).await;
    assert_eq!(shown["data"][0]["reactions"][0]["count"], 2);

    let at = format!("/api/chats/messages/{chat}");
    site.delete(&at, &one).await.ok();
    site.delete(&at, &one).await.refused(404, "message_not_found");
    edit(&site, chat, &one, "back").await.refused(404, "message_not_found");
    react(&site, chat, &two, "🎉").await.refused(404, "message_not_found");
    let shown = messages(&site, room, &two).await;
    let message = &shown["data"][0];
    assert!(message.get("message").is_none() && message.get("deleted_at").is_some(), "{message}");
    assert_eq!((&message["media"], &message["reactions"]), (&json!([]), &json!([])));
    assert_eq!(site.number("SELECT count(*) FROM chat_reactions").await, 0);
    assert_eq!(site.number("SELECT count(*) FROM deleted_files").await, 1);
}

#[sqlx::test(migrations = "./migrations")]
async fn the_read_position_never_moves_back(db: PgPool) {
    let site = Site::new(db).await;
    let (one, two, three) = (site.student("one").await, site.student("two").await, site.student("three").await);
    let room = private(&site, &one, &two).await;
    let other = private(&site, &one, &three).await;
    let first = say(&site, room, &one, "1").await;
    let second = say(&site, room, &one, "2").await;
    let elsewhere = say(&site, other, &three, "3").await;
    let position = async || {
        site.number(&format!(
            "SELECT last_read_chat_id FROM chat_room_members WHERE room_id = {room} AND user_id = {}",
            two.id
        ))
        .await
    };
    assert!(messages(&site, room, &one).await["meta"].get("read_at").is_none());

    read(&site, room, &two, second).await.ok();
    assert_eq!(position().await, second);
    read(&site, room, &two, first).await.ok();
    read(&site, room, &two, elsewhere).await.ok();
    assert_eq!(position().await, second);
    let meta = messages(&site, room, &one).await["meta"].clone();
    assert_eq!(meta["read_up_to"], second);
    assert!(meta.get("read_at").is_some());
    read(&site, room, &two, 0).await.refused(400, "bad_request");

    let page = site.get(&format!("/api/chats/rooms/{room}/messages?limit=1"), &one).await.ok();
    assert_eq!(ids(&page["data"], "chat_id"), [second]);
    let next = page["meta"]["next_cursor"].as_str().unwrap();
    let page = site.get(&format!("/api/chats/rooms/{room}/messages?limit=1&cursor={next}"), &one).await.ok();
    assert_eq!(ids(&page["data"], "chat_id"), [first]);
    assert!(page["meta"].get("next_cursor").is_none());
}

#[sqlx::test(migrations = "./migrations")]
async fn unread_and_muted_rooms_are_listed(db: PgPool) {
    let site = Site::new(db).await;
    let (one, two, three) = (site.student("one").await, site.student("two").await, site.student("three").await);
    let room = private(&site, &one, &two).await;
    let quiet = made_group(&site, &one, &[&two]).await;
    let chat = say(&site, room, &one, "hi").await;
    say(&site, quiet, &one, "all").await;
    assert_eq!(unread(&site, &one).await, (vec![], vec![]), "own messages are read");
    assert_eq!(unread(&site, &two).await, (vec![room, quiet], vec![]));

    let mute = format!("/api/chats/rooms/{quiet}/mute");
    assert_eq!(site.post(&mute, &two, Value::Null).await.ok()["is_muted"], true);
    assert_eq!(unread(&site, &two).await, (vec![room, quiet], vec![quiet]));
    read(&site, room, &two, chat).await.ok();
    assert_eq!(unread(&site, &two).await, (vec![quiet], vec![quiet]));
    assert_eq!(site.post(&mute, &two, Value::Null).await.ok()["is_muted"], false);

    // Messages from before someone joined are not unread.
    add(&site, quiet, &one, &[three.id]).await.ok();
    assert_eq!(unread(&site, &three).await, (vec![], vec![]));
    let list = site.get("/api/chats/rooms?limit=1", &two).await.ok();
    assert_eq!(ids(&list["data"], "room_id"), [quiet]);
    assert_eq!(
        (&list["data"][0]["unread_count"], &list["data"][0]["last_message"]["message"]),
        (&json!(1), &json!("all"))
    );
    let next = list["meta"]["next_cursor"].as_str().unwrap();
    let list = site.get(&format!("/api/chats/rooms?limit=1&cursor={next}"), &two).await.ok();
    assert_eq!(ids(&list["data"], "room_id"), [room]);
    assert!(list["meta"].get("next_cursor").is_none());
}

#[sqlx::test(migrations = "./migrations")]
async fn a_chat_with_someone_who_left_does_not_stay_unread(db: PgPool) {
    let site = Site::new(db).await;
    let (one, two) = (site.student("one").await, site.student("two").await);
    let room = private(&site, &one, &two).await;
    say(&site, room, &two, "goodbye").await;
    site.leaves(&two).await;

    // Nothing can be marked read there (403), so the badge would never go away.
    assert!(!unread(&site, &one).await.0.contains(&room));
    send_form(&site, room, &one, &[("message", "x")], &[]).await.refused(403, "blocked");
}

#[sqlx::test(migrations = "./migrations")]
async fn a_shared_post_shows_only_to_those_who_may_see_it(db: PgPool) {
    let site = Site::new(db).await;
    let (author, follower, stranger, blocker) = (
        site.student("author").await,
        site.student("follower").await,
        site.student("stranger").await,
        site.student("blocker").await,
    );
    site.follow(&follower, &author).await;
    let post = site.write_post(&author, "for followers").await;
    site.run(&format!("UPDATE users SET is_private = true WHERE user_id = {}", author.id)).await;
    site.block(&blocker, &follower).await;
    let at = format!("/api/threads/{post}/share/chat");
    let with = |ids: Vec<i64>| json!({ "user_ids": ids, "message": "see this" });

    site.post(&at, &stranger, with(vec![follower.id])).await.refused(404, "post_not_found");
    site.post(&at, &follower, with(vec![])).await.refused(400, "user_ids_required");
    site.post(&at, &follower, with(vec![follower.id])).await.refused(400, "no_recipients");
    site.post(&at, &follower, with(vec![blocker.id])).await.refused(400, "share_failed");
    let shared = site.post(&at, &follower, with(vec![stranger.id, author.id, blocker.id])).await.ok();
    assert_eq!(shared["recipient_count"], 2);
    let shares = format!("SELECT share_count::bigint FROM threads WHERE thread_id = {post}");
    assert_eq!(site.number(&shares).await, 1);

    let room = private(&site, &follower, &stranger).await;
    let seen = messages(&site, room, &follower).await;
    assert_eq!(seen["data"][0]["shared_thread"]["content"], "for followers");
    let hidden = messages(&site, room, &stranger).await["data"][0]["shared_thread"].clone();
    assert_eq!((&hidden["deleted"], &hidden["content"]), (&json!(true), &json!("")));
    assert!(hidden.get("author").is_none(), "{hidden}");
}

#[sqlx::test(migrations = "./migrations")]
async fn a_message_sent_again_is_made_once(db: PgPool) {
    let site = Site::new(db).await;
    let (one, two) = (site.student("one").await, site.student("two").await);
    let room = private(&site, &one, &two).await;
    let send = async |key: &str| {
        let body = "--x\r\nContent-Disposition: form-data; name=\"message\"\r\n\r\nhi\r\n--x--\r\n";
        let request = Request::builder()
            .method(Method::POST)
            .uri(format!("/api/chats/rooms/{room}/messages"))
            .header(header::ORIGIN, ORIGIN)
            .header(header::AUTHORIZATION, format!("Bearer {}", one.token))
            .header(header::CONTENT_TYPE, "multipart/form-data; boundary=x")
            .header(header::CONTENT_LENGTH, body.len())
            .header("idempotency-key", key)
            .body(Body::from(body))
            .unwrap();
        site.ask(request).await.ok()
    };
    let key = "0b0f4f0e-7c5d-4a8e-9a55-0f7c2a6f4c11";
    let first = send(key).await;
    assert_eq!(send(key).await, first);
    assert_eq!(site.number("SELECT count(*) FROM chats").await, 1);
    send("1b0f4f0e-7c5d-4a8e-9a55-0f7c2a6f4c11").await;
    assert_eq!(site.number("SELECT count(*) FROM chats").await, 2);
}
