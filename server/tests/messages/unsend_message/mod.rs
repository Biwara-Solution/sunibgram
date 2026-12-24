use super::*;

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
