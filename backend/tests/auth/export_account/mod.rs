use super::*;
use sunibgram::features::auth::export_account::{PARTS, export};

#[sqlx::test(migrations = "./migrations")]
async fn a_copy_has_everything_of_one_person_and_nothing_of_others(db: PgPool) {
    let site = Site::new(db).await;
    let (ana, bella) = (site.student("ana").await, site.student("bella").await);
    let picture = photo();
    let form = [("content", "my post")];
    site.form(Method::POST, "/api/threads", Some(&ana), &form, &[("files", "a.png", &picture)]).await.ok();
    let post = site.write_post(&bella, "their post").await;
    site.post(&format!("/api/threads/{post}/like"), &ana, Value::Null).await.ok();
    site.follow(&ana, &bella).await;
    let room = site.post("/api/chats/rooms/private", &ana, json!({ "target_user_id": bella.id })).await.ok()["room_id"]
        .as_i64()
        .unwrap();
    let at = format!("/api/chats/rooms/{room}/messages");
    for (who, words) in [(&ana, "my secret"), (&bella, "their secret")] {
        site.form(Method::POST, &at, Some(who), &[("message", words)], &[("files", "b.png", &picture)]).await.ok();
    }

    assert!(export(&site.app, "nobody@binus.ac.id").await.unwrap_err().is("user_not_found"));
    let copy = export(&site.app, &ana.email.to_uppercase()).await.unwrap();
    assert_eq!(copy["account"][0]["email"], json!(ana.email));
    assert_eq!(copy["posts"][0]["content"], "my post");
    assert_eq!(copy["likes"][0]["thread_id"], post);
    assert_eq!(copy["following"][0]["user_name"], "bella");
    assert_eq!(copy["messages"][0]["message"], "my secret");
    assert_eq!(copy["files"].as_array().unwrap().len(), 2);
    let text = copy.to_string();
    for other in ["their post", "their secret", "password", "$argon2", &bella.email] {
        assert!(!text.contains(other), "{other} in {text}");
    }
}

/// A new table about people has to be in the copy, or here with the reason.
#[sqlx::test(migrations = "./migrations")]
async fn every_table_about_a_person_is_in_the_copy(db: PgPool) {
    const NOT_IN_IT: &[&str] = &[
        // Written by `messages::message::written_by`.
        "chats",
        // Notices are made from what others did.
        "notifications",
        // Numbers of posts for each day. The totals are with the posts.
        "post_views",
        // What an admin did in their work, not as a student.
        "admin_actions",
        "event_reviews",
    ];
    let tables: Vec<String> = sqlx::query_scalar(
        "SELECT DISTINCT conrelid::regclass::text FROM pg_constraint WHERE contype = 'f' AND confrelid = 'users'::regclass",
    )
    .fetch_all(&db)
    .await
    .unwrap();
    assert!(tables.len() > 30);
    for table in tables {
        let copied = PARTS.iter().any(|(_, sql)| {
            sql.split_whitespace()
                .collect::<Vec<_>>()
                .windows(2)
                .any(|two| ["FROM", "JOIN", "(FROM"].contains(&two[0]) && two[1] == table)
        });
        assert!(copied != NOT_IN_IT.contains(&table.as_str()), "{table}");
    }
}
