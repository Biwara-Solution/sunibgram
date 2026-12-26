use super::*;

#[sqlx::test(migrations = false)]
async fn a_database_from_before_the_rewrite_is_refused(db: PgPool) {
    let site_settings = settings(&db);
    sqlx::raw_sql("CREATE TABLE threads (thread_id bigint)").execute(&db).await.unwrap();
    let refused = db::migrate(&site_settings).await.unwrap_err();
    assert!(refused.contains("before the rewrite"), "{refused}");
    sqlx::raw_sql("DROP TABLE threads").execute(&db).await.unwrap();
    for _ in 0..2 {
        db::migrate(&site_settings).await.unwrap();
    }
    // The release before starts again after a newer one changed the database.
    sqlx::raw_sql(
        "INSERT INTO _sqlx_migrations (version, description, success, checksum, execution_time)
        VALUES (9999, 'from a newer release', true, '', 0)",
    )
    .execute(&db)
    .await
    .unwrap();
    db::migrate(&site_settings).await.unwrap();
}
