use super::*;
use sunibgram::features::activity::remind_of_events;

#[sqlx::test(migrations = "./migrations")]
async fn a_reminder_comes_once_a_day_before_to_those_who_joined_in_time(db: PgPool) {
    let site = Site::new(db).await;
    let organiser = site.student("organiser").await;
    let early = site.student("early").await;
    let late = site.student("late").await;
    run(
        &site,
        &format!(
            "INSERT INTO events (user_id, title, status, start_time, end_time) VALUES
            ({0}, 'Tomorrow', 'approved', now() + interval '20 hours', now() + interval '30 hours'),
            ({0}, 'Next week', 'approved', now() + interval '7 days', now() + interval '8 days'),
            ({0}, 'Not approved', 'pending', now() + interval '20 hours', now() + interval '30 hours');
        INSERT INTO event_participants (user_id, event_id, joined_at)
            SELECT {1}, id, now() - interval '3 days' FROM events;
        INSERT INTO event_participants (user_id, event_id) SELECT {2}, id FROM events",
            organiser.id, early.id, late.id
        ),
    )
    .await;
    let jobs = join_all((0..3).map(|_| remind_of_events::remind_of_events(site.app.clone()))).await;
    jobs.into_iter().for_each(|job| job.unwrap());
    remind_of_events::remind_of_events(site.app.clone()).await.unwrap();
    assert_eq!(number(&site, "SELECT count(*) FROM notifications").await, 1);
    let list = notices(&site, &early, "filter=communities").await;
    assert_eq!(kinds(&list), ["event_reminder"]);
    assert_eq!(list[0]["title"], "Tomorrow");
    assert!(list[0]["event_start"].is_string());
    assert_eq!(notices(&site, &late, "").await.len(), 0);

    // A new time is a new reminder, on the same row.
    run(&site, "UPDATE events SET start_time = start_time + interval '1 hour' WHERE title = 'Tomorrow'").await;
    remind_of_events::remind_of_events(site.app.clone()).await.unwrap();
    assert_eq!(number(&site, "SELECT count(*) FROM notifications").await, 1);
    run(&site, "DELETE FROM event_participants").await;
    assert_eq!(notices(&site, &early, "").await.len(), 0);
}
