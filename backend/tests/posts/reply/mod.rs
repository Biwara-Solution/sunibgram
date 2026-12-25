use super::*;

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
