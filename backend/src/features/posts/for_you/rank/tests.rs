use super::*;

/// Made by the first version of this app, which students know. Whoever changes a number above changes the
/// feed on purpose, and then these answers no longer hold.
#[derive(Deserialize)]
struct Answer {
    viewer: i64,
    history: History,
    posts: Vec<Valued>,
    order: Vec<Ranked>,
}

#[derive(Deserialize)]
struct Valued {
    #[serde(flatten)]
    post: Candidate,
    value: f64,
}

#[test]
fn the_same_feed_as_before() {
    let now = "2026-12-25T05:00:00Z".parse().unwrap();
    let answers: Vec<Answer> = serde_json::from_str(include_str!("answers.json")).unwrap();
    for (number, answer) in answers.into_iter().enumerate() {
        for Valued { post, value } in &answer.posts {
            let got = post.value(&answer.history);
            assert!((got - value).abs() < 1e-9, "feed {number}, post {}: {got}, not {value}", post.thread_id);
        }
        let pool = answer.posts.into_iter().map(|valued| valued.post).collect();
        assert_eq!(rank(answer.viewer, pool, &answer.history, now), answer.order, "feed {number}");
    }
}

fn post(id: i64, user: i64, hours: i64, now: DateTime<Utc>) -> Candidate {
    Candidate {
        thread_id: id,
        user_id: user,
        repost_of: None,
        topics: String::new(),
        created_at: now - TimeDelta::hours(hours),
        likes: 0.0,
        replies: 0.0,
        shares: 0.0,
        saves: 0.0,
        views: 0.0,
        reports: 0.0,
        liked_by_followed: 0,
        seen: 0,
        followed: false,
        same_faculty: false,
        same_campus: false,
        in_my_community: false,
        popular: false,
    }
}

/// The eight sample posts on the page about the algorithm, with their scores and order.
#[test]
fn the_example_on_the_about_page() {
    let now = Utc::now();
    let done = |points: f64, replies: f64| Done { points, replies };
    let history: History = [
        ("p1", done(31.0, 6.0)),
        ("p2", done(1.0, 0.0)),
        ("p3", done(11.0, 1.0)),
        ("p7", done(2.0, 0.0)),
        ("p8", done(1.0, 0.0)),
        ("study", done(14.0, 0.0)),
        ("humour", done(3.0, 0.0)),
        ("design", done(11.0, 0.0)),
        ("campus", done(5.0, 0.0)),
        ("market", done(1.0, 0.0)),
    ]
    .into_iter()
    .map(|(key, done)| (key.to_owned(), done))
    .collect();
    // id, person, topic, hours, faculty, campus, followed, liked by, views, likes, replies, shares, saves, reports
    let samples = [
        (1, 1, "study", 3, true, true, true, 2, [120., 14., 9., 1., 3., 0.], 8.149332),
        (2, 2, "humour", 7, false, true, false, 1, [2400., 410., 22., 60., 15., 3.], 0.872263),
        (3, 3, "design", 5, false, true, false, 1, [210., 26., 7., 6., 19., 0.], 3.922786),
        (4, 4, "campus", 1, true, true, false, 0, [12., 1., 2., 0., 0., 0.], 1.549524),
        (5, 1, "study", 2, true, true, true, 0, [60., 5., 1., 0., 0., 0.], 5.898805),
        (6, 6, "gaming", 10, false, false, false, 0, [1500., 190., 41., 22., 8., 0.], 0.005455),
        (7, 7, "study", 6, false, true, false, 4, [340., 52., 31., 4., 6., 0.], 3.547760),
        (8, 8, "market", 20, false, true, true, 0, [180., 3., 2., 0., 2., 0.], 0.366672),
    ];
    let mut pool = Vec::new();
    for (id, user, topic, hours, same_faculty, same_campus, followed, liked_by_followed, counts, score) in samples {
        let [views, likes, replies, shares, saves, reports] = counts;
        let sample = Candidate {
            topics: topic.into(),
            same_faculty,
            same_campus,
            followed,
            liked_by_followed,
            views,
            likes,
            replies,
            shares,
            saves,
            reports,
            ..post(id, user, hours, now)
        };
        let got = sample.value(&history) / (1.0 + hours as f64 / HALF_LIFE);
        assert!((got - score).abs() < 1e-6, "post {id}: {got}, not {score}");
        pool.push(sample);
    }
    let order: Vec<i64> = rank(99, pool, &history, now).into_iter().map(|post| post.id).collect();
    assert_eq!(order, [1, 3, 7, 4, 5, 2, 8, 6]);
}

#[test]
fn nobody_appears_twice_within_three_places() {
    let now = Utc::now();
    // Person 1 has the six best posts. Nine others have the rest.
    let author = |id: i64| if id > 6 { 2 + id % 9 } else { 1 };
    let pool = (1..=30)
        .map(|id| Candidate { replies: (31 - id) as f64, views: 500.0, ..post(id, author(id), 1, now) })
        .collect();
    let order = rank(99, pool, &History::new(), now);
    assert_eq!(order.len(), 30);
    for near in order.windows(4) {
        let mut people: Vec<i64> = near.iter().map(|post| author(post.id)).collect();
        people.sort_unstable();
        people.dedup();
        assert_eq!(people.len(), 4, "{near:?}");
    }
}
