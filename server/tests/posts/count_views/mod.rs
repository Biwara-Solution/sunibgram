use super::*;
use sunibgram::features::posts::count_views;

#[sqlx::test(migrations = "./migrations")]
async fn a_view_counts_each_person_once_and_never_the_author(db: PgPool) {
    let site = Site::new(db).await;
    let author = site.student("author").await;
    let mut readers = Vec::new();
    for name in ["one", "two", "three"] {
        readers.push(site.student(name).await);
    }
    let post = site.write_post(&author, "x").await;
    let other = site.write_post(&author, "y").await;
    act(&site, &readers[0], post, "repost").await.ok();
    let repost = number(&site, "SELECT max(thread_id) FROM threads").await;
    let look = |who: &Person, posts: Value| {
        let token = who.token.clone();
        let site = &site;
        async move {
            site.send(Method::POST, "/api/threads/seen", Some(&token), None, Some(json!({ "posts": posts }))).await
        }
    };
    look(&author, json!([])).await.refused(400, "bad_request");
    let many: Vec<Value> = (0..51).map(|_| json!({ "id": post })).collect();
    look(&author, json!(many)).await.refused(400, "bad_request");
    look(&author, json!([{ "id": post }])).await.ok();
    let both = join_all(readers.iter().enumerate().map(|(turn, who)| {
        let mut list = vec![
            json!({ "id": post, "seconds": 3, "from": "for_you" }),
            json!({ "id": other }),
            json!({ "id": 999_999 }),
        ];
        if turn % 2 == 1 {
            list.reverse();
        }
        look(who, json!(list))
    }))
    .await;
    both.into_iter().for_each(|answer| {
        answer.ok();
    });
    look(&readers[1], json!([{ "id": repost, "from": "search" }, { "id": post }])).await.ok();
    count_views::count_views(site.app.clone()).await.unwrap();
    count_views::count_views(site.app.clone()).await.unwrap();
    let views = |id: i64| format!("SELECT view_count::bigint FROM threads WHERE thread_id = {id}");
    assert_eq!(number(&site, &views(post)).await, 3);
    assert_eq!(number(&site, &views(other)).await, 3);
    assert_eq!(number(&site, &views(repost)).await, 0);
    assert_eq!(number(&site, "SELECT sum(views)::bigint FROM post_views").await, 6);

    // Opening the profile and following count once, and only a follow that happened.
    let visit = |followed: bool| format!("/api/threads/{post}/visit?followed={followed}");
    for _ in 0..2 {
        site.post(&visit(false), &readers[2], Value::Null).await.ok();
        site.post(&visit(true), &readers[2], Value::Null).await.ok();
        site.post(&visit(false), &author, Value::Null).await.ok();
    }
    let visits = format!("SELECT profile_visits::bigint FROM threads WHERE thread_id = {post}");
    let follows = format!("SELECT follows_from::bigint FROM threads WHERE thread_id = {post}");
    assert_eq!((number(&site, &visits).await, number(&site, &follows).await), (1, 0));
    site.follow(&readers[2], &author).await;
    for _ in 0..2 {
        site.post(&visit(true), &readers[2], Value::Null).await.ok();
    }
    assert_eq!(number(&site, &follows).await, 1);

    run(&site, &format!("UPDATE post_seen SET seen_at = now() - interval '31 days' WHERE thread_id = {other}")).await;
    delete_old_seen::delete_old(site.app.clone()).await.unwrap();
    assert_eq!(number(&site, &format!("SELECT count(*) FROM post_seen WHERE thread_id = {other}")).await, 0);
    assert!(number(&site, "SELECT count(*) FROM post_seen").await > 0);
    assert_eq!(number(&site, &views(other)).await, 3, "totals stay");
}
