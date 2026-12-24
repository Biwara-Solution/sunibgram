use super::*;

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
