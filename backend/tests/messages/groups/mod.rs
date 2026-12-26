use super::*;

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
async fn members_change_the_name_and_photo_of_a_group(db: PgPool) {
    let site = Site::new(db).await;
    let (owner, member, outsider) =
        (site.student("owner").await, site.student("member").await, site.student("outsider").await);
    let room = made_group(&site, &owner, &[&member]).await;
    let at = format!("/api/chats/rooms/{room}");
    let picture = photo();
    let change = async |who: &Person, name: &str, files: usize| {
        let photos = [("avatar", "a.png", picture.as_slice())];
        site.form(Method::PATCH, &at, Some(who), &[("name", name)], &photos[..files]).await
    };
    change(&outsider, "Mine", 1).await.refused(403, "not_a_member");
    change(&member, " ", 1).await.refused(400, "name_required");
    assert!(site.stored.names().is_empty(), "a refused change keeps no file");
    change(&member, "Finals", 1).await.ok();
    let shown = site.get(&at, &owner).await.ok();
    assert_eq!(shown["name"], "Finals");
    let first = shown["avatar_url"].as_str().unwrap().to_owned();
    assert!(!first.is_empty());
    change(&member, "Finals 2", 0).await.ok();
    assert_eq!(site.get(&at, &owner).await.ok()["avatar_url"], first, "no new photo keeps the old one");
    change(&owner, "Finals 2", 1).await.ok();
    assert_ne!(site.get(&at, &owner).await.ok()["avatar_url"], first);
    assert_eq!(site.number("SELECT count(*) FROM deleted_files").await, 1, "the old photo goes");
}

#[sqlx::test(migrations = "./migrations")]
async fn the_owner_deletes_a_group_with_everything_in_it(db: PgPool) {
    let site = Site::new(db).await;
    let (owner, member) = (site.student("owner").await, site.student("member").await);
    let room = made_group(&site, &owner, &[&member]).await;
    let picture = photo();
    send_form(&site, room, &member, &[], &[("files", "a.png", &picture)]).await.ok();
    let at = format!("/api/chats/rooms/{room}");
    site.delete(&at, &member).await.refused(403, "not_owner");
    site.delete(&at, &owner).await.ok();
    site.get(&at, &member).await.refused(404, "room_not_found");
    assert_eq!(site.number("SELECT count(*) FROM chats").await, 0);
    assert_eq!(site.number("SELECT count(*) FROM deleted_files").await, 1);

    let two = private(&site, &owner, &member).await;
    site.delete(&format!("/api/chats/rooms/{two}"), &owner).await.refused(400, "not_a_group");
    add(&site, two, &owner, &[member.id]).await.refused(400, "not_a_group");
}

/// The app sends the same key when it did not get the answer.
#[sqlx::test(migrations = "./migrations")]
async fn a_second_try_makes_nothing_twice(db: PgPool) {
    let site = Site::new(db).await;
    let (owner, member) = (site.student("owner").await, site.student("member").await);
    let post = site.write_post(&owner, "x").await;
    let again = async |path: &str, body: Value| {
        let key = uuid::Uuid::new_v4().to_string();
        let mut answers = Vec::new();
        for _ in 0..2 {
            let request = Request::builder()
                .method(Method::POST)
                .uri(path)
                .header(header::ORIGIN, ORIGIN)
                .header(header::AUTHORIZATION, format!("Bearer {}", owner.token))
                .header(header::CONTENT_TYPE, "application/json")
                .header("idempotency-key", &key);
            answers.push(site.ask(request.body(Body::from(body.to_string())).unwrap()).await.ok());
        }
        assert_eq!(answers[0], answers[1], "{path}");
    };
    again("/api/chats/rooms/group", json!({ "name": "Study", "member_ids": [member.id] })).await;
    assert_eq!(site.number("SELECT count(*) FROM chat_rooms").await, 1);
    again(&format!("/api/threads/{post}/share/chat"), json!({ "user_ids": [member.id] })).await;
    assert_eq!(site.number("SELECT count(*) FROM chats WHERE shared_thread_id IS NOT NULL").await, 1);
}
