//! Writing posts, answers, quotes, reposts, polls and 24-hour posts, and what can be done with them.

use axum::{
    body::Body,
    extract::Request,
    http::{Method, header},
};
use futures_util::future::join_all;
use serde_json::{Value, json};
use sqlx::{AssertSqlSafe, PgPool};
use sunibgram::{
    core::files,
    posts::{self, archive, seen},
};

use crate::site::{Answer, ORIGIN, Person, Site, photo, post_id};

pub async fn write(site: &Site, who: &Person, fields: &[(&str, &str)]) -> Answer {
    site.form(Method::POST, "/api/threads", Some(who), fields, &[]).await
}

async fn with_files(site: &Site, who: &Person, fields: &[(&str, &str)], files: &[(&str, &str, &[u8])]) -> Answer {
    site.form(Method::POST, "/api/threads", Some(who), fields, files).await
}

pub async fn reply(site: &Site, who: &Person, to: i64, content: &str) -> Answer {
    write(site, who, &[("content", content), ("parent_id", &to.to_string())]).await
}

pub async fn act(site: &Site, who: &Person, post: i64, action: &str) -> Answer {
    site.post(&format!("/api/threads/{post}/{action}"), who, Value::Null).await
}

pub async fn undo(site: &Site, who: &Person, post: i64, action: &str) -> Answer {
    site.delete(&format!("/api/threads/{post}/{action}"), who).await
}

pub async fn read(site: &Site, who: &Person, post: i64) -> Answer {
    site.get(&format!("/api/threads/{post}"), who).await
}

pub async fn number(site: &Site, sql: &str) -> i64 {
    sqlx::query_scalar(AssertSqlSafe(sql)).fetch_one(site.db()).await.unwrap()
}

pub async fn run(site: &Site, sql: &str) {
    sqlx::raw_sql(AssertSqlSafe(sql)).execute(site.db()).await.unwrap();
}

/// A poll of two choices, and the ids of the choices.
async fn poll(site: &Site, who: &Person) -> (i64, i64, i64) {
    let fields =
        [("poll_question", "?"), ("poll_options", "a"), ("poll_options", "b"), ("poll_duration_seconds", "300")];
    let answer = write(site, who, &fields).await.ok();
    let options = &answer["poll"]["options"];
    (post_id(&answer), options[0]["option_id"].as_i64().unwrap(), options[1]["option_id"].as_i64().unwrap())
}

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
async fn photos_of_a_post_keep_their_order_and_leave_when_it_does(db: PgPool) {
    let site = Site::new(db).await;
    let ana = site.student("ana").await;
    let picture = photo();
    let one: (&str, &str, &[u8]) = ("files", "a.png", &picture);
    with_files(&site, &ana, &[], &[one; 5]).await.refused(422, "too_many_files");
    with_files(&site, &ana, &[], &[one, ("files", "b.exe", &picture)]).await.refused(400, "file_type");
    with_files(&site, &ana, &[], &[one, ("files", "b.png", b"<html>")]).await.refused(400, "file_type");
    let large = [picture.clone(), vec![0; 5 << 20]].concat();
    with_files(&site, &ana, &[], &[("files", "big.png", &large)]).await.refused(400, "file_too_large");
    assert!(site.stored.names().is_empty());

    let answer = with_files(&site, &ana, &[], &[one; 4]).await.ok();
    let post = post_id(&answer);
    let media: Vec<i64> =
        answer["media"].as_array().unwrap().iter().map(|media| media["media_id"].as_i64().unwrap()).collect();
    assert!(media.is_sorted() && media.len() == 4, "{media:?}");
    assert_eq!((&answer["media"][0]["width"], &answer["media"][0]["height"]), (&json!(64), &json!(48)));
    assert_eq!(site.stored.names().len(), 4);

    let edit = |fields: Vec<(&'static str, String)>| {
        let (site, ana) = (&site, &ana);
        async move {
            let fields: Vec<(&str, &str)> = fields.iter().map(|(name, value)| (*name, value.as_str())).collect();
            site.form(Method::PUT, &format!("/api/threads/{post}"), Some(ana), &fields, &[]).await
        }
    };
    edit(vec![("keep_media_ids", "999999".into())]).await.refused(404, "media_not_found");
    edit(vec![("keep_media_ids", "x".into())]).await.refused(400, "bad_request");
    edit(vec![("keep_media_ids", String::new())]).await.refused(400, "post_empty");
    edit(vec![("content", "words".into())]).await.ok();
    assert_eq!(read(&site, &ana, post).await.ok()["media"].as_array().unwrap().len(), 4, "nothing said, all stay");
    edit(vec![("content", "two".into()), ("keep_media_ids", format!("{},{}", media[0], media[2]))]).await.ok();
    let now = read(&site, &ana, post).await.ok();
    assert_eq!(now["media"].as_array().unwrap().len(), 2);
    assert_eq!(now["content"], "two");
    files::delete_waiting(site.app.clone()).await.unwrap();
    assert_eq!(site.stored.names().len(), 2);

    site.delete(&format!("/api/threads/{post}"), &ana).await.ok();
    files::delete_waiting(site.app.clone()).await.unwrap();
    assert!(site.stored.names().is_empty());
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
async fn only_the_author_changes_or_deletes_a_post(db: PgPool) {
    let site = Site::new(db).await;
    let ana = site.student("ana").await;
    let bella = site.student("bella").await;
    let post = site.write_post(&ana, "#Old words").await;
    let path = format!("/api/threads/{post}");
    let permission = format!("{path}/reply-permission");
    let wish = json!({ "reply_permission": "MUTUAL" });
    site.form(Method::PUT, &path, Some(&bella), &[("content", "mine now")], &[]).await.refused(403, "not_yours");
    site.delete(&path, &bella).await.refused(403, "not_yours");
    site.patch(&permission, &bella, wish.clone()).await.refused(403, "not_yours");
    site.form(Method::PUT, &path, Some(&ana), &[("poll_duration_seconds", "300")], &[])
        .await
        .refused(400, "poll_fixed");
    site.form(Method::PUT, &path, Some(&ana), &[("content", "")], &[]).await.refused(400, "post_empty");
    site.form(Method::PUT, &path, Some(&ana), &[("content", &"a".repeat(501))], &[])
        .await
        .refused(400, "content_too_long");
    // Read once, so that a copy exists.
    assert_eq!(read(&site, &bella, post).await.ok()["content"], "#Old words");
    site.form(Method::PUT, &path, Some(&ana), &[("content", "new #words")], &[]).await.ok();
    assert_eq!(read(&site, &bella, post).await.ok()["content"], "new #words");
    let tags: String = sqlx::query_scalar(
        "SELECT string_agg(h.name, ' ') FROM thread_hashtags t JOIN hashtags h ON h.id = t.hashtag_id",
    )
    .fetch_one(site.db())
    .await
    .unwrap();
    assert_eq!(tags, "words");
    site.patch(&permission, &ana, wish.clone()).await.ok();
    assert_eq!(read(&site, &bella, post).await.ok()["reply_permission"], "MUTUAL");

    let answer = post_id(&reply(&site, &ana, post, "re").await.ok());
    site.patch(&format!("/api/threads/{answer}/reply-permission"), &ana, wish).await.refused(400, "bad_request");
    act(&site, &bella, post, "repost").await.ok();
    let repost = number(&site, "SELECT max(thread_id) FROM threads").await;
    site.form(Method::PUT, &format!("/api/threads/{repost}"), Some(&bella), &[("content", "x")], &[])
        .await
        .refused(400, "bad_request");
}

#[sqlx::test(migrations = "./migrations")]
async fn a_deleted_post_takes_its_reposts_and_leaves_its_answers(db: PgPool) {
    let site = Site::new(db).await;
    let ana = site.student("ana").await;
    let bella = site.student("bella").await;
    let root = site.write_post(&ana, "root").await;
    let child = post_id(&reply(&site, &bella, root, "child").await.ok());
    let quote = post_id(&write(&site, &bella, &[("content", "look"), ("quote_id", &root.to_string())]).await.ok());
    act(&site, &bella, root, "repost").await.ok();
    for action in ["like", "bookmark"] {
        act(&site, &bella, root, action).await.ok();
    }
    assert_eq!(read(&site, &ana, root).await.ok()["stats"]["comments"], 1);
    site.delete(&format!("/api/threads/{root}"), &ana).await.ok();
    site.delete(&format!("/api/threads/{root}"), &ana).await.refused(404, "post_not_found");
    assert_eq!(number(&site, "SELECT count(*) FROM threads").await, 2);
    assert_eq!(
        number(&site, "SELECT count(*) FROM likes").await + number(&site, "SELECT count(*) FROM bookmarks").await,
        0
    );
    let quoted = read(&site, &bella, quote).await.ok();
    assert_eq!(quoted["quote"], json!({ "id": root, "deleted": true }));
    // The answer is still its author's. Others do not get it in a list: the post could have been private.
    let mine = site.get(&format!("/api/threads/user/{}/replies", bella.id), &bella).await.ok();
    assert_eq!(mine["data"][0]["id"], child);
    let theirs = site.get(&format!("/api/threads/user/{}/replies", bella.id), &ana).await.ok();
    assert_eq!(theirs["data"].as_array().unwrap().len(), 0);
}

#[sqlx::test(migrations = "./migrations")]
async fn who_may_reply_is_what_the_author_of_the_first_post_chose(db: PgPool) {
    let site = Site::new(db).await;
    let author = site.student("author").await;
    let followed = site.student("followed").await;
    let mutual = site.student("mutual").await;
    let fan = site.student("fan").await;
    let blocked = site.student("blocked").await;
    site.follow(&author, &followed).await;
    site.follow(&author, &mutual).await;
    site.follow(&mutual, &author).await;
    site.follow(&fan, &author).await;
    site.follow(&author, &blocked).await;
    site.post(&format!("/api/users/{}/block", blocked.id), &author, Value::Null).await.ok();
    let people = [&author, &followed, &mutual, &fan, &blocked];
    for (permission, may) in [("EVERYONE", 4), ("FOLLOWING", 3), ("MUTUAL", 2)] {
        let fields = [("content", "?"), ("reply_permission", permission)];
        let root = post_id(&write(&site, &author, &fields).await.ok());
        let allowed: &[&str] = match may {
            4 => &["author", "followed", "mutual", "fan"],
            3 => &["author", "followed", "mutual"],
            _ => &["author", "mutual"],
        };
        // Also below an answer: the first post decides.
        let answer = post_id(&reply(&site, &author, root, "below").await.ok());
        for who in people {
            for parent in [root, answer] {
                let tried = reply(&site, who, parent, "re").await;
                assert_eq!(
                    tried.status.is_success(),
                    allowed.contains(&who.name.as_str()),
                    "{permission}, {}: {}",
                    who.name,
                    tried.body
                );
            }
            if who.name != "blocked" {
                let shown = read(&site, who, root).await.ok();
                assert_eq!(shown["cannot_reply"] == json!(true), !allowed.contains(&who.name.as_str()));
            }
        }
    }
}

#[sqlx::test(migrations = "./migrations")]
async fn a_reply_to_a_repost_follows_the_rules_of_the_post_behind_it(db: PgPool) {
    let site = Site::new(db).await;
    let author = site.student("author").await;
    let fan = site.student("fan").await;
    let stranger = site.student("stranger").await;
    let fields = [("content", "?"), ("reply_permission", "FOLLOWING")];
    let root = post_id(&write(&site, &author, &fields).await.ok());
    act(&site, &fan, root, "repost").await.ok();
    let repost = number(&site, "SELECT max(thread_id) FROM threads").await;
    reply(&site, &stranger, root, "no").await.refused(403, "cannot_reply");
    reply(&site, &stranger, repost, "through the repost").await.refused(403, "cannot_reply");
}

#[sqlx::test(migrations = "./migrations")]
async fn a_private_account_is_answered_and_shared_by_its_followers_only(db: PgPool) {
    let site = Site::new(db).await;
    let owner = site.student("owner").await;
    let fan = site.student("fan").await;
    let stranger = site.student("stranger").await;
    site.follow(&fan, &owner).await;
    site.put("/api/user-settings/me", &owner, json!({ "is_private": true })).await.ok();
    let post = site.write_post(&owner, "secret").await;
    reply(&site, &stranger, post, "re").await.refused(403, "account_private");
    for action in ["like", "bookmark", "repost", "share/copy", "hide"] {
        act(&site, &stranger, post, action).await.refused(404, "post_not_found");
    }
    reply(&site, &fan, post, "re").await.ok();
    act(&site, &fan, post, "like").await.ok();
    act(&site, &fan, post, "repost").await.refused(400, "author_private");
    act(&site, &owner, post, "repost").await.ok();
    // Taking a like back works also after the door closed.
    undo(&site, &fan, post, "unlike").await.ok();
    act(&site, &fan, post, "like").await.ok();
    site.delete(&format!("/api/users/{}/unfollow", owner.id), &fan).await.ok();
    undo(&site, &fan, post, "unlike").await.ok();
    assert_eq!(number(&site, "SELECT like_count::bigint FROM threads WHERE content = 'secret'").await, 0);
}

#[sqlx::test(migrations = "./migrations")]
async fn counts_never_drift_from_their_rows(db: PgPool) {
    let site = Site::new(db).await;
    let ana = site.student("ana").await;
    let bella = site.student("bella").await;
    let post = site.write_post(&ana, "x").await;
    let row = format!("FROM threads WHERE thread_id = {post}");
    for (action, undone, column, rows) in [
        ("like", "unlike", "like_count", format!("SELECT count(*) FROM likes WHERE thread_id = {post}")),
        (
            "bookmark",
            "unbookmark",
            "bookmark_count",
            format!("SELECT count(*) FROM bookmarks WHERE thread_id = {post}"),
        ),
        (
            "repost",
            "unrepost",
            "repost_count",
            format!("SELECT count(*) FROM threads WHERE original_thread_id = {post}"),
        ),
    ] {
        let counter = format!("SELECT {column}::bigint {row}");
        join_all((0..6).map(|_| act(&site, &bella, post, action))).await.into_iter().for_each(|answer| {
            answer.ok();
        });
        assert_eq!((number(&site, &counter).await, number(&site, &rows).await), (1, 1), "{action}");
        join_all((0..6).map(|_| undo(&site, &bella, post, undone))).await.into_iter().for_each(|answer| {
            answer.ok();
        });
        assert_eq!((number(&site, &counter).await, number(&site, &rows).await), (0, 0), "{undone}");
    }
    join_all((0..6).map(|_| reply(&site, &bella, post, "re"))).await.into_iter().for_each(|answer| {
        answer.ok();
    });
    assert_eq!(number(&site, &format!("SELECT comment_count::bigint {row}")).await, 6);
    let mine = number(&site, "SELECT max(thread_id) FROM threads").await;
    site.delete(&format!("/api/threads/{mine}"), &bella).await.ok();
    assert_eq!(number(&site, &format!("SELECT comment_count::bigint {row}")).await, 5);
    act(&site, &bella, post, "share/copy").await.ok();
    assert_eq!(act(&site, &bella, post, "share/copy").await.ok()["share_count"], 2);
}

#[sqlx::test(migrations = "./migrations")]
async fn a_repost_stands_for_the_post_behind_it(db: PgPool) {
    let site = Site::new(db).await;
    let ana = site.student("ana").await;
    let bella = site.student("bella").await;
    let post = site.write_post(&ana, "origin").await;
    act(&site, &bella, post, "repost").await.ok();
    let repost = number(&site, "SELECT max(thread_id) FROM threads").await;
    for action in ["like", "bookmark", "repost"] {
        act(&site, &ana, repost, action).await.ok();
    }
    let shown = read(&site, &ana, repost).await.ok();
    assert_eq!(shown["original_thread_id"], post);
    assert_eq!(shown["reposted_by_username"], "bella");
    assert_eq!(shown["content"], "origin");
    assert_eq!(shown["stats"]["likes"], 1);
    assert_eq!(shown["stats"]["reposts"], 2);
    for flag in ["is_liked", "is_bookmarked", "is_reposted"] {
        assert_eq!(shown[flag], true, "{flag}");
    }
    let quote = write(&site, &ana, &[("content", "so"), ("quote_id", &repost.to_string())]).await.ok();
    assert_eq!(quote["quote"]["id"], post);
    for action in ["unlike", "unbookmark", "unrepost"] {
        undo(&site, &ana, repost, action).await.ok();
    }
    let shown = read(&site, &ana, post).await.ok();
    assert_eq!((&shown["stats"]["likes"], &shown["stats"]["reposts"]), (&json!(0), &json!(1)));
}

#[sqlx::test(migrations = "./migrations")]
async fn a_vote_counts_once_and_can_move_until_the_poll_ends(db: PgPool) {
    let site = Site::new(db).await;
    let ana = site.student("ana").await;
    let bella = site.student("bella").await;
    let (post, a, b) = poll(&site, &ana).await;
    let (other, c, _) = poll(&site, &ana).await;
    let vote = |who: &Person, option: i64| {
        let token = who.token.clone();
        let site = &site;
        async move {
            let path = format!("/api/threads/{post}/poll/vote");
            site.send(Method::POST, &path, Some(&token), None, Some(json!({ "option_id": option }))).await
        }
    };
    vote(&ana, a).await.refused(403, "own_poll");
    vote(&bella, 0).await.refused(400, "bad_request");
    vote(&bella, 999_999).await.refused(404, "option_not_found");
    vote(&bella, c).await.refused(400, "bad_request");
    join_all([a, b, a, b, a, b].map(|option| vote(&bella, option))).await.into_iter().for_each(|answer| {
        answer.ok();
    });
    let counted = format!(
        "SELECT sum(o.vote_count)::bigint FROM thread_poll_options o JOIN thread_polls p USING (poll_id)
        WHERE p.thread_id = {post}"
    );
    assert_eq!(number(&site, &counted).await, 1);
    vote(&bella, b).await.ok();
    let shown = read(&site, &bella, post).await.ok();
    assert_eq!(shown["poll"]["total_votes"], 1);
    assert_eq!(shown["poll"]["user_voted_option_id"], b);
    assert_eq!(shown["poll"]["options"][1]["vote_count"], 1);
    assert_eq!(shown["poll"]["options"][1]["percent"], 100.0);
    assert!(read(&site, &ana, post).await.ok()["poll"].get("user_voted_option_id").is_none());
    run(&site, "UPDATE thread_polls SET ends_at = now() - interval '1 second'").await;
    vote(&bella, a).await.refused(400, "poll_ended");
    let plain = site.write_post(&ana, "no poll").await;
    site.post(&format!("/api/threads/{plain}/poll/vote"), &bella, json!({ "option_id": a }))
        .await
        .refused(404, "poll_not_found");
    assert_ne!(post, other);
}

#[sqlx::test(migrations = "./migrations")]
async fn a_24_hour_post_ends_and_only_its_author_keeps_it(db: PgPool) {
    let site = Site::new(db).await;
    let ana = site.student("ana").await;
    let bella = site.student("bella").await;
    let post = post_id(&write(&site, &ana, &[("content", "gone tomorrow"), ("day", "true")]).await.ok());
    let quote = post.to_string();
    reply(&site, &bella, post, "me too").await.refused(400, "answer_with_message");
    reply(&site, &ana, post, "me too").await.refused(400, "answer_with_message");
    write(&site, &bella, &[("content", "look"), ("quote_id", &quote)]).await.refused(400, "day_post_of_other");
    act(&site, &bella, post, "repost").await.refused(400, "day_post_of_other");
    site.get(&format!("/api/threads/{post}/reactions"), &bella).await.refused(403, "day_post_of_other");
    act(&site, &bella, post, "like").await.ok();
    act(&site, &ana, post, "pin").await.refused(400, "cannot_pin");
    let theirs = read(&site, &bella, post).await.ok();
    assert_eq!(theirs["stats"]["likes"], 0);
    assert!(theirs["ends_at"].is_string());
    assert_eq!(read(&site, &ana, post).await.ok()["stats"]["likes"], 1);

    // Archived early, it comes back for the rest of its day only.
    let path = format!("/api/threads/{post}/archive");
    act(&site, &ana, post, "archive").await.ok();
    read(&site, &bella, post).await.refused(404, "post_not_found");
    site.delete(&path, &ana).await.ok();
    let back = read(&site, &bella, post).await.ok();
    assert!(back["ends_at"].is_string());

    run(
        &site,
        "UPDATE threads SET created_at = created_at - interval '25 hours',
        archived_at = archived_at - interval '25 hours'",
    )
    .await;
    posts::forget(&site.app, &[post]).await;
    for viewer in [&ana, &bella] {
        read(&site, viewer, post).await.refused(404, "post_not_found");
        let why = site.get(&format!("/api/threads/{post}/chain"), viewer).await;
        assert_eq!(why.body["hidden"]["reason"], "ended", "{}", why.body);
        why.refused(403, "post_hidden");
    }
    let archived = site.get("/api/threads/archive", &ana).await.ok();
    assert_eq!(archived["data"][0]["id"], post);
    assert_eq!(archived["data"][0]["archive_rule"], "day");
    site.delete(&path, &ana).await.refused(400, "day_post_ended");
}

#[sqlx::test(migrations = "./migrations")]
async fn an_archived_conversation_leaves_every_list_and_comes_back(db: PgPool) {
    let site = Site::new(db).await;
    let ana = site.student("ana").await;
    let bella = site.student("bella").await;
    let caca = site.student("caca").await;
    site.follow(&bella, &ana).await;
    let root = site.write_post(&ana, "word root").await;
    let child = post_id(&reply(&site, &bella, root, "word child").await.ok());
    let answer = post_id(&reply(&site, &ana, child, "word answer").await.ok());
    act(&site, &caca, answer, "repost").await.ok();
    let repost = number(&site, "SELECT max(thread_id) FROM threads").await;
    for who in [&ana, &bella] {
        act(&site, who, root, "like").await.ok();
        act(&site, who, root, "bookmark").await.ok();
    }
    let paths = [
        "/api/explore/latest?q=word".to_owned(),
        "/api/explore/top?q=word".to_owned(),
        format!("/api/threads/user/{}", ana.id),
        format!("/api/threads/user/{}/replies", bella.id),
        format!("/api/threads/user/{}/reposts", caca.id),
        "/api/threads/following".to_owned(),
        "/api/likes".to_owned(),
        "/api/bookmarks".to_owned(),
        "/api/threads".to_owned(),
    ];
    let conversation = [root, child, answer, repost];
    let found = async |who: &Person| {
        let mut found = 0;
        for path in &paths {
            let list = site.get(path, who).await.ok();
            found += list["data"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|post| conversation.contains(&post["id"].as_i64().unwrap()))
                .count();
        }
        found
    };
    let before = found(&bella).await;
    assert!(before > 8, "{before}");

    act(&site, &bella, root, "archive").await.refused(403, "not_yours");
    act(&site, &bella, child, "archive").await.refused(400, "not_a_post");
    act(&site, &ana, root, "archive").await.ok();
    for who in [&ana, &bella, &caca] {
        assert_eq!(found(who).await, 0, "{}", who.name);
        for post in conversation {
            read(&site, who, post).await.refused(404, "post_not_found");
        }
    }
    let mine = site.get("/api/threads/archive", &ana).await.ok();
    assert_eq!(mine["data"].as_array().unwrap().len(), 1);
    assert_eq!(mine["data"][0]["id"], root);
    assert_eq!(mine["data"][0]["archive_rule"], "author");
    let theirs = site.get("/api/threads/archive", &bella).await.ok();
    assert_eq!(theirs["data"].as_array().unwrap().len(), 0);
    site.delete(&format!("/api/threads/{root}/archive"), &bella).await.refused(403, "not_yours");
    site.delete(&format!("/api/threads/{root}/archive"), &ana).await.ok();
    for post in conversation {
        read(&site, &bella, post).await.ok();
    }
}

#[sqlx::test(migrations = "./migrations")]
async fn old_posts_leave_by_the_rule_of_their_author(db: PgPool) {
    let site = Site::new(db).await;
    let ana = site.student("ana").await;
    let bella = site.student("bella").await;
    let plain = site.write_post(&ana, "plain").await;
    let back = site.write_post(&ana, "back").await;
    let pinned = site.write_post(&ana, "pinned").await;
    reply(&site, &ana, pinned, "below").await.ok();
    let foreign = site.write_post(&bella, "foreign").await;
    run(&site, "UPDATE threads SET created_at = now() - interval '31 days'").await;
    let fresh = site.write_post(&ana, "fresh").await;
    posts::forget(&site.app, &[plain, back, pinned, foreign]).await;
    act(&site, &ana, pinned, "pin").await.ok();
    act(&site, &ana, back, "archive").await.ok();
    site.delete(&format!("/api/threads/{back}/archive"), &ana).await.ok();

    archive::archive_old(&site.app, None).await.unwrap();
    read(&site, &bella, plain).await.ok();
    assert_eq!(site.get("/api/threads/archive/old?days=30", &ana).await.ok()["count"], 1);
    site.get("/api/threads/archive/old?days=31", &ana).await.refused(400, "bad_request");
    site.put("/api/threads/archive/after", &ana, json!({ "days": 7 })).await.refused(400, "bad_request");
    site.put("/api/threads/archive/after", &ana, json!({ "days": 30 })).await.ok();
    read(&site, &bella, plain).await.refused(404, "post_not_found");
    for post in [back, pinned, fresh, foreign] {
        read(&site, &bella, post).await.ok();
    }
    let gone = number(&site, "SELECT count(*) FROM threads WHERE archive_rule = 'age'").await;
    assert_eq!(gone, 1);
    assert_eq!(site.get("/api/user-settings/me", &ana).await.ok()["archive_after_days"], 30);
}

#[sqlx::test(migrations = "./migrations")]
async fn one_post_is_pinned_on_top_of_the_profile(db: PgPool) {
    let site = Site::new(db).await;
    let ana = site.student("ana").await;
    let bella = site.student("bella").await;
    let old = site.write_post(&ana, "old").await;
    let middle = site.write_post(&ana, "middle").await;
    let new = site.write_post(&ana, "new").await;
    act(&site, &bella, old, "pin").await.refused(403, "not_yours");
    let answer = post_id(&reply(&site, &ana, old, "re").await.ok());
    act(&site, &ana, answer, "pin").await.refused(400, "cannot_pin");
    act(&site, &ana, middle, "pin").await.ok();
    act(&site, &ana, old, "pin").await.ok();
    let path = format!("/api/threads/user/{}", ana.id);
    let ids = async |path: String| {
        let list = site.get(&path, &bella).await.ok();
        let ids: Vec<i64> = list["data"].as_array().unwrap().iter().map(|post| post["id"].as_i64().unwrap()).collect();
        (ids, list)
    };
    let (first, list) = ids(path.clone()).await;
    assert_eq!(first, [old, new, middle]);
    assert_eq!(list["data"][0]["is_pin"], true);
    assert!(list["data"][1].get("is_pin").is_none());
    let (first, list) = ids(format!("{path}?limit=1")).await;
    assert_eq!(first, [old, new]);
    let cursor = list["meta"]["next_cursor"].as_str().unwrap();
    let (second, _) = ids(format!("{path}?limit=5&cursor={cursor}")).await;
    assert_eq!(second, [middle], "the pinned post shows once");
    undo(&site, &ana, old, "unpin").await.ok();
    assert_eq!(ids(path).await.0, [new, middle, old]);
}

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
    seen::count_views(site.app.clone()).await.unwrap();
    seen::count_views(site.app.clone()).await.unwrap();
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
    seen::delete_old(site.app.clone()).await.unwrap();
    assert_eq!(number(&site, &format!("SELECT count(*) FROM post_seen WHERE thread_id = {other}")).await, 0);
    assert!(number(&site, "SELECT count(*) FROM post_seen").await > 0);
    assert_eq!(number(&site, &views(other)).await, 3, "totals stay");
}

#[sqlx::test(migrations = "./migrations")]
async fn scores_follow_the_reactions_without_waiting_for_a_post_in_use(db: PgPool) {
    let site = Site::new(db).await;
    let ana = site.student("ana").await;
    run(
        &site,
        &format!(
            "INSERT INTO threads (thread_id, user_id, content, like_count, comment_count, repost_count, bookmark_count,
            share_count, created_at)
        SELECT i, {}, 'x', 1, 1, 1, 1, 1, now() - (i = 4)::int * interval '8 days' FROM generate_series(1, 4) i",
            ana.id
        ),
    )
    .await;
    let scores = async || {
        let scores: Vec<f64> =
            sqlx::query_scalar("SELECT feed_score FROM threads ORDER BY thread_id").fetch_all(site.db()).await.unwrap();
        scores
    };
    let mut busy = site.db().begin().await.unwrap();
    sqlx::query("UPDATE threads SET view_count = view_count + 1 WHERE thread_id = 2")
        .execute(&mut *busy)
        .await
        .unwrap();
    let job = seen::score_posts(site.app.clone());
    tokio::time::timeout(std::time::Duration::from_secs(5), job).await.expect("the job does not wait").unwrap();
    assert_eq!(scores().await, [15.0, 0.0, 15.0, 0.0]);
    busy.rollback().await.unwrap();
    seen::score_posts(site.app.clone()).await.unwrap();
    assert_eq!(scores().await, [15.0, 15.0, 15.0, 0.0]);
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
