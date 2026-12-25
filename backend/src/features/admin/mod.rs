mod campuses;
mod categories;
mod clear_cache;
mod close_user;
pub mod delete_old_actions;
mod faculties;
mod list_users;
mod naming;
mod overview;
pub mod paged;
mod report_types;
mod roles;
mod schema;
mod show_user;

use crate::{app::App, platform::http::admins_only};
use axum::{
    Router,
    middleware::from_fn_with_state,
    routing::{get, post, put},
};

pub fn routes(app: &App) -> Router<App> {
    // Some of these share their address with a route that everyone reads.
    let admin = Router::new()
        .route("/admin/overview", get(overview::overview))
        .route("/admin/cache/clear", post(clear_cache::clear_cache))
        .route("/admin/roles", get(roles::roles).post(roles::add_role))
        .route("/admin/roles/{id}", put(roles::rename_role).delete(roles::delete_role))
        .route("/admin/faculties", get(faculties::faculties_in_use))
        .route("/admin/categories", get(categories::categories_in_use))
        .route("/faculties", post(faculties::add_faculty))
        .route("/faculties/{id}", put(faculties::rename_faculty).delete(faculties::delete_faculty))
        .route("/categories", post(categories::add_category))
        .route("/categories/{id}", put(categories::rename_category).delete(categories::delete_category))
        .route("/violations", post(report_types::add_violation))
        .route("/violations/{id}", put(report_types::change_violation).delete(report_types::delete_violation))
        .route("/admin/users", get(list_users::list))
        .route("/admin/users/{id}", get(show_user::one))
        .route("/admin/users/{id}/close", post(close_user::close))
        .route("/admin/users/{id}/reopen", post(close_user::reopen))
        .route("/admin/schema", get(schema::schema))
        .route_layer(from_fn_with_state(app.clone(), admins_only));
    admin.route("/categories", get(categories::categories)).route("/violations", get(report_types::violations))
}

/// What a visitor reads before signing in.
pub fn open_routes() -> Router<App> {
    Router::new().route("/faculties", get(faculties::faculties)).route("/faculty-locations", get(campuses::campuses))
}
