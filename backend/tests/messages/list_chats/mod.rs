use super::*;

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
async fn a_room_that_cannot_be_opened_does_not_take_the_list_away(db: PgPool) {
    let site = Site::new(db).await;
    let (one, two, three) = (site.student("one").await, site.student("two").await, site.student("three").await);
    let (broken, whole) = (private(&site, &one, &two).await, private(&site, &one, &three).await);
    say(&site, broken, &one, "lost").await;
    say(&site, whole, &one, "still here").await;
    site.run(&format!("UPDATE chat_rooms SET encrypted_key = '-' WHERE room_id = {broken}")).await;
    let list = site.get("/api/chats/rooms", &one).await.ok();
    assert_eq!(ids(&list["data"], "room_id"), [whole, broken]);
    let words = |n: usize| &list["data"][n]["last_message"]["message"];
    assert_eq!((words(0), words(1)), (&json!("still here"), &Value::Null));
}
