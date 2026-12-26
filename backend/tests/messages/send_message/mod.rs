use super::*;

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

#[sqlx::test(migrations = "./migrations")]
async fn a_person_puts_six_reactions_on_a_message(db: PgPool) {
    let site = Site::new(db).await;
    let (one, two) = (site.student("one").await, site.student("two").await);
    let room = private(&site, &one, &two).await;
    let chat = say(&site, room, &one, "hi").await;
    for emoji in ["👍", "😂", "😮", "😢", "🔥", "🎉"] {
        react(&site, chat, &one, emoji).await.ok();
    }
    react(&site, chat, &one, "👍").await.ok();
    react(&site, chat, &one, "💯").await.refused(400, "too_many_reactions");
    react(&site, chat, &two, "💯").await.ok();
    assert_eq!(site.number("SELECT count(*) FROM chat_reactions").await, 7);
}
