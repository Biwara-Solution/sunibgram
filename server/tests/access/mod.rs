use axum::http::Method;
use sqlx::PgPool;

use crate::support::Site;

/// Every GET route under /api except the open ones: faculties, campuses and "is this username free".
const ROUTES: &[&str] = &[
    "/notifications",
    "/notifications/new-count",
    "/admin/roles",
    "/admin/faculties",
    "/admin/categories",
    "/admin/overview",
    "/admin/schema",
    "/admin/users",
    "/admin/users/1",
    "/categories",
    "/violations",
    "/bookmark-collections",
    "/bookmark-collections/1",
    "/bookmark-collections/1/threads",
    "/communities/1",
    "/communities/1/members",
    "/communities/1/bans",
    "/communities/1/requests",
    "/communities/1/threads",
    "/communities/1/threads/media",
    "/communities/1/community-events",
    "/community-events/1",
    "/community-events/1/comments",
    "/events",
    "/events/admin",
    "/events/1",
    "/events/1/threads",
    "/explore/top",
    "/explore/latest",
    "/explore/communities",
    "/explore/people",
    "/users/suggested",
    "/users/suggested/preview",
    "/users/onboarding/suggestions",
    "/users/search-share",
    "/users/me/blocks",
    "/users/me/mutes",
    "/hashtags/topics",
    "/feedback",
    "/feeds",
    "/feeds/1",
    "/feeds/1/threads",
    "/insights",
    "/insights/posts/1",
    "/chats/rooms",
    "/chats/unread",
    "/chats/rooms/1",
    "/chats/rooms/1/members",
    "/chats/rooms/1/messages",
    "/follows/me/requested",
    "/follows/1/following",
    "/follows/1/followers",
    "/profile/me",
    "/profile/me/onboarding/status",
    "/profile/1",
    "/profile/1/username-history",
    "/user-settings/me",
    "/threads",
    "/threads/mention",
    "/threads/archive",
    "/threads/archive/old",
    "/threads/feed/new-count",
    "/threads/following",
    "/threads/faculty",
    "/threads/user/1",
    "/threads/user/1/media",
    "/threads/user/1/replies",
    "/threads/user/1/reposts",
    "/threads/1",
    "/threads/1/chain",
    "/threads/1/quotes",
    "/threads/1/reactions",
    "/likes",
    "/bookmarks",
    "/reports",
    "/reports/1",
];

#[sqlx::test(migrations = "./migrations")]
async fn reading_needs_a_sign_in(db: PgPool) {
    let site = Site::new(db).await;
    for route in ROUTES {
        for token in [None, Some("not-a-token")] {
            let answer = site.send(Method::GET, &format!("/api{route}"), token, None, None).await;
            assert_eq!(answer.status.as_u16(), 401, "{route} {token:?}: {}", answer.body);
        }
    }
}
