use super::*;

#[sqlx::test(migrations = "./migrations")]
async fn every_table_says_what_it_is(db: PgPool) {
    let site = Site::new(db).await;
    let silent: Vec<String> = sqlx::query_scalar(
        "SELECT c.relname::text FROM pg_class c WHERE c.relkind = 'r' AND c.relnamespace = 'public'::regnamespace
            AND c.relname <> '_sqlx_migrations' AND obj_description(c.oid) IS NULL",
    )
    .fetch_all(site.db())
    .await
    .unwrap();
    assert!(silent.is_empty(), "{silent:?}");
}
