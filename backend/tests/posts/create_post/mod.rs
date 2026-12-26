use super::*;

#[sqlx::test(migrations = "./migrations")]
async fn a_post_needs_words_or_something_to_show_and_holds_500_letters(db: PgPool) {
    let site = Site::new(db).await;
    let ana = site.student("ana").await;
    write(&site, &ana, &[]).await.refused(400, "post_empty");
    write(&site, &ana, &[("content", "  \r\n ")]).await.refused(400, "post_empty");
    write(&site, &ana, &[("content", &"é".repeat(501))]).await.refused(400, "content_too_long");
    write(&site, &ana, &[("content", &"é".repeat(500))]).await.ok();
    write(&site, &ana, &[("content", "x"), ("reply_permission", "NOBODY")]).await.refused(400, "bad_request");
    write(&site, &ana, &[("content", "x"), ("quote_id", "999")]).await.refused(404, "post_not_found");
    write(&site, &ana, &[("content", "x"), ("parent_id", "999")]).await.refused(404, "post_not_found");
    write(&site, &ana, &[("content", "x"), ("parent_id", "abc")]).await.refused(400, "bad_request");
    let first = site.write_post(&ana, "first").await.to_string();
    for (field, value) in [("reply_permission", "MUTUAL"), ("quote_id", first.as_str()), ("day", "true")] {
        write(&site, &ana, &[("content", "x"), ("parent_id", &first), (field, value)])
            .await
            .refused(400, "bad_request");
    }
    let lasts = ("poll_duration_seconds", "300");
    let two = [("poll_options", "a"), ("poll_options", "b")];
    write(&site, &ana, &[two[0], two[1], lasts, ("parent_id", &first)]).await.refused(400, "poll_in_reply");
    write(&site, &ana, &[two[0], two[1], lasts, ("day", "true")]).await.refused(400, "poll_in_day_post");
    let long = "a".repeat(26);
    for fields in [
        vec![two[0], lasts],
        vec![two[0], two[1], two[0], two[1], two[0], lasts],
        vec![two[0], ("poll_options", " "), lasts],
        vec![two[0], ("poll_options", long.as_str()), lasts],
        vec![two[0], two[1]],
        vec![two[0], two[1], ("poll_duration_seconds", "299")],
        vec![two[0], two[1], ("poll_duration_seconds", "604801")],
    ] {
        write(&site, &ana, &fields).await.refused(400, "bad_poll");
    }
    write(&site, &ana, &[two[0], two[1], two[0], two[1], ("poll_duration_seconds", "604800")]).await.ok();
    assert_eq!(number(&site, "SELECT count(*) FROM threads").await, 3);
}

#[sqlx::test(migrations = "./migrations")]
async fn a_post_that_cannot_be_saved_leaves_no_file(db: PgPool) {
    let site = Site::new(db).await;
    let ana = site.student("ana").await;
    run(&site, "ALTER TABLE thread_hashtags ADD CONSTRAINT never CHECK (false)").await;
    let picture = photo();
    let fields = [("content", "#tag"), ("poll_options", "a"), ("poll_options", "b"), ("poll_duration_seconds", "300")];
    let files: [(&str, &str, &[u8]); 3] = [
        ("files", "a.png", &picture),
        ("poll_option_images", "a.png", &picture),
        ("poll_option_images", "b.png", &picture),
    ];
    with_files(&site, &ana, &fields, &files).await.refused(500, "internal");
    assert!(site.stored.names().is_empty(), "{:?}", site.stored.names());
    assert_eq!(number(&site, "SELECT count(*) FROM threads").await, 0);
}

#[sqlx::test(migrations = "./migrations")]
async fn an_event_takes_posts_from_those_who_joined(db: PgPool) {
    let site = Site::new(db).await;
    let organiser = site.student("organiser").await;
    let guest = site.student("guest").await;
    let stranger = site.student("stranger").await;
    let event: String = sqlx::query_scalar(
        "INSERT INTO events (user_id, title, status, start_time, end_time)
        VALUES ($1, 'Fair', 'approved', now(), now() + interval '1 day') RETURNING id::text",
    )
    .bind(organiser.id)
    .fetch_one(site.db())
    .await
    .unwrap();
    run(&site, &format!("INSERT INTO event_participants (user_id, event_id) VALUES ({}, '{event}')", guest.id)).await;
    let fields = [("content", "here"), ("event_id", event.as_str())];
    write(&site, &stranger, &fields).await.refused(400, "join_event_first");
    assert_eq!(write(&site, &guest, &fields).await.ok()["event_name"], "Fair");
    write(&site, &organiser, &fields).await.ok();
    write(&site, &guest, &[("content", "x"), ("event_id", "nope")]).await.refused(400, "bad_request");
    run(&site, "UPDATE events SET status = 'pending'").await;
    write(&site, &guest, &fields).await.refused(400, "event_not_open");
    write(&site, &stranger, &fields).await.refused(404, "event_not_found");
}

#[sqlx::test(migrations = "./migrations")]
async fn the_same_post_sent_again_is_made_once(db: PgPool) {
    let site = Site::new(db).await;
    let ana = site.student("ana").await;
    let bella = site.student("bella").await;
    let send = |who: &Person, key: &'static str, content: &'static str| {
        let body = format!("--x\r\nContent-Disposition: form-data; name=\"content\"\r\n\r\n{content}\r\n--x--\r\n");
        let request = Request::builder()
            .method(Method::POST)
            .uri("/api/threads")
            .header(header::ORIGIN, ORIGIN)
            .header(header::AUTHORIZATION, format!("Bearer {}", who.token))
            .header(header::CONTENT_TYPE, "multipart/form-data; boundary=x")
            .header(header::CONTENT_LENGTH, body.len())
            .header("idempotency-key", key)
            .body(Body::from(body))
            .unwrap();
        site.ask(request)
    };
    const A: &str = "aaaaaaaa-aaaa-4aaa-aaaa-aaaaaaaaaaaa";
    const B: &str = "bbbbbbbb-aaaa-4aaa-aaaa-aaaaaaaaaaaa";
    send(&ana, A, "").await.refused(400, "post_empty");
    let first = post_id(&send(&ana, A, "one").await.ok());
    let again = send(&ana, A, "one").await;
    assert_eq!(again.status.as_u16(), 201);
    assert_eq!(post_id(&again.body), first);
    assert_ne!(post_id(&send(&bella, A, "one").await.ok()), first);
    let answers = join_all((0..5).map(|_| send(&ana, B, "two"))).await;
    for answer in answers {
        if !answer.status.is_success() {
            answer.refused(409, "still_sending");
        }
    }
    assert_eq!(number(&site, "SELECT count(*) FROM threads").await, 3);
}

#[sqlx::test(migrations = "./migrations")]
async fn a_community_has_no_24_hour_posts(db: PgPool) {
    let site = Site::new(db).await;
    let admin = site.admin("boss").await;
    let community = site.community(&admin, "Chess", "PUBLIC").await;
    let form = [("content", "today"), ("day", "true")];
    let path = format!("/api/communities/{community}/threads");
    site.form(Method::POST, &path, Some(&admin), &form, &[]).await.refused(400, "day_post_in_community");
}

#[sqlx::test(migrations = "./migrations")]
async fn a_gif_stays_at_klipy(db: PgPool) {
    let site = Site::new(db).await;
    let one = site.student("one").await;
    let gif = |url: &str| json!([{ "url": url, "width": 480, "height": 270, "place": 0 }]).to_string();
    let cat = gif("https://static.klipy.com/cat.gif");
    let picture = photo();

    // The GIF was chosen before the photo, so it comes first.
    let both = site
        .form(
            Method::POST,
            "/api/threads",
            Some(&one),
            &[("content", ""), ("gifs", &cat)],
            &[("files", "a.png", &picture)],
        )
        .await
        .ok();
    assert_eq!(both["media"][0]["url"], "https://static.klipy.com/cat.gif");
    assert_eq!((&both["media"][0]["width"], &both["media"][0]["height"]), (&json!(480), &json!(270)));
    assert!(both["media"][1]["url"].as_str().unwrap().contains("/media/"));

    let alone = site.form(Method::POST, "/api/threads", Some(&one), &[("gifs", &cat)], &[]).await.ok();
    let at = format!("/api/threads/{}", post_id(&alone));
    let dog = gif("https://static.klipy.com/dog.gif");
    let kept = alone["media"][0]["media_id"].to_string();
    let fields = [("content", ""), ("keep_media_ids", kept.as_str()), ("gifs", &dog)];
    site.form(Method::PUT, &at, Some(&one), &fields, &[]).await.ok();
    let now = site.get(&at, &one).await.ok();
    let urls: Vec<&str> = now["media"].as_array().unwrap().iter().map(|m| m["url"].as_str().unwrap()).collect();
    assert_eq!(urls, ["https://static.klipy.com/cat.gif", "https://static.klipy.com/dog.gif"]);

    site.delete(&at, &one).await.ok();
    assert_eq!(number(&site, "SELECT count(*) FROM deleted_files").await, 0);

    let wrong = gif("https://evil.com/cat.gif");
    site.form(Method::POST, "/api/threads", Some(&one), &[("gifs", &wrong)], &[]).await.refused(400, "bad_gif");
    let five =
        json!(vec![json!({ "url": "https://klipy.com/a.gif", "width": 1, "height": 1, "place": 9 }); 5]).to_string();
    site.form(Method::POST, "/api/threads", Some(&one), &[("gifs", &five)], &[]).await.refused(422, "too_many_files");
}
