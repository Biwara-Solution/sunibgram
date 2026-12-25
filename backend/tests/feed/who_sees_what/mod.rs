use super::*;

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
    let community = json!({ "reason": "members", "community_id": 2, "community_name": "Closed" });
    assert_eq!(why.body["hidden"], community, "someone outside does not learn who wrote it");
    reply(&site, &member, 102, "re").await.refused(403, "members_only");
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
