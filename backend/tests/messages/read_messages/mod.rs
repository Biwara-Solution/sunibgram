use super::*;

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
async fn a_group_message_is_read_when_the_slowest_member_read_it(db: PgPool) {
    let site = Site::new(db).await;
    let (one, two, three) = (site.student("one").await, site.student("two").await, site.student("three").await);
    let room = made_group(&site, &one, &[&two, &three]).await;
    let first = say(&site, room, &one, "1").await;
    let second = say(&site, room, &one, "2").await;
    let up_to = async || messages(&site, room, &one).await["meta"]["read_up_to"].as_i64().unwrap();
    read(&site, room, &two, second).await.ok();
    assert!(up_to().await < first, "three read nothing");
    read(&site, room, &three, first).await.ok();
    assert_eq!(up_to().await, first);
    site.leaves(&three).await;
    assert_eq!(up_to().await, second, "who left does not hold it up");
}
