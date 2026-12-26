use super::*;
use crate::support::Answer;

/// A website of a few files, each with its own name in it.
struct Website {
    site: Site,
    folder: std::path::PathBuf,
}

impl Website {
    async fn new(db: PgPool) -> Self {
        let folder = std::env::temp_dir().join(format!("sunibgram-site-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(folder.join("about")).unwrap();
        std::fs::create_dir_all(folder.join("id/about")).unwrap();
        std::fs::write(folder.join("200.html"), "the app").unwrap();
        for page in ["about", "about/help", "about/demo", "id/about", "id/about/help"] {
            std::fs::write(folder.join(format!("{page}.html")), page).unwrap();
        }
        std::fs::write(folder.join("robots.txt"), "robots").unwrap();
        std::fs::create_dir_all(folder.join("_app/immutable")).unwrap();
        std::fs::write(folder.join("_app/immutable/a.js"), "code").unwrap();
        let web_dir = folder.to_str().unwrap().to_owned();
        Self { site: Site::with(db, |config| config.web_dir = web_dir).await, folder }
    }

    async fn open(&self, path: &str, cookie: Option<&str>) -> Answer {
        self.site.send(Method::GET, path, None, cookie, None).await
    }
}

impl Drop for Website {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.folder);
    }
}

fn header_of<'a>(answer: &'a Answer, name: &str) -> &'a str {
    answer.headers.get(name).map_or("", |value| value.to_str().unwrap())
}

#[sqlx::test(migrations = "./migrations")]
async fn a_visitor_sees_the_front_page_and_a_student_the_app(db: PgPool) {
    let website = Website::new(db).await;
    let visitor = website.open("/", None).await;
    assert_eq!(visitor.body, "about");
    let student = website.open("/", Some("a-secret")).await;
    assert_eq!(student.body, "the app");
    for answer in [&visitor, &student] {
        let vary: Vec<_> = answer.headers.get_all(header::VARY).iter().collect();
        assert!(vary.iter().any(|value| *value == "cookie"), "{vary:?}");
    }

    // The browser still has the front page when somebody logs in.
    let request = Request::builder()
        .uri("/")
        .header(header::COOKIE, "sid=a-secret")
        .header(header::IF_MODIFIED_SINCE, header_of(&visitor, "last-modified"));
    let after = website.site.ask(request.body(Body::empty()).unwrap()).await;
    assert_eq!((after.status.as_u16(), after.body), (200, json!("the app")));
}

#[sqlx::test(migrations = "./migrations")]
async fn a_public_page_is_its_own_file_in_both_languages(db: PgPool) {
    let website = Website::new(db).await;
    for (path, file) in [
        ("/about", "about"),
        ("/about/help", "about/help"),
        ("/id", "id/about"),
        ("/id/about", "id/about"),
        ("/id/about/help", "id/about/help"),
        ("/robots.txt", "robots"),
        // The app says itself that there is no such page.
        ("/about/nothing", "the app"),
        ("/aboutme", "the app"),
        ("/explore", "the app"),
    ] {
        assert_eq!(website.open(path, None).await.body, file, "{path}");
    }
    let one = website.open("/about/help/?from=mail", None).await;
    assert_eq!((one.status.as_u16(), header_of(&one, "location")), (308, "/about/help?from=mail"));
    let moved = website.open("/about/threads", None).await;
    assert_eq!((moved.status.as_u16(), header_of(&moved, "location")), (307, "/about/posts"));
}

#[sqlx::test(migrations = "./migrations")]
async fn only_the_demo_stands_in_a_frame_and_only_public_pages_are_for_search(db: PgPool) {
    let website = Website::new(db).await;
    let demo = website.open("/about/demo", None).await;
    assert_eq!(header_of(&demo, "x-frame-options"), "SAMEORIGIN");
    assert!(header_of(&demo, "content-security-policy").starts_with("frame-ancestors 'self';"));
    assert_eq!(header_of(&demo, "x-robots-tag"), "noindex");
    for (path, cookie, robots) in
        [("/", None, ""), ("/", Some("a-secret"), "noindex"), ("/id/about/help", None, ""), ("/login", None, "noindex")]
    {
        let answer = website.open(path, cookie).await;
        assert_eq!(header_of(&answer, "x-frame-options"), "DENY", "{path}");
        assert!(header_of(&answer, "content-security-policy").starts_with("frame-ancestors 'none';"), "{path}");
        assert_eq!(header_of(&answer, "x-robots-tag"), robots, "{path}");
    }
}

#[sqlx::test(migrations = "./migrations")]
async fn a_browser_keeps_code_for_a_year_and_never_that_it_was_not_there(db: PgPool) {
    let website = Website::new(db).await;
    let code = website.open("/_app/immutable/a.js", None).await;
    assert!(header_of(&code, "cache-control").contains("immutable"), "{:?}", code.headers);
    let gone = website.open("/_app/immutable/old.js", None).await;
    assert_eq!((gone.status.as_u16(), header_of(&gone, "cache-control")), (404, "no-store"));
}
