pub mod account;
mod ask_deletion;
mod change_password;
pub mod close_account;
mod code;
pub mod delete_account;
pub mod delete_old_codes;
pub mod delete_old_sessions;
pub mod export_account;
mod forgot_password;
mod guard;
pub mod keep_account;
mod leaving;
mod login;
mod logout;
mod password;
mod refresh;
mod register;
mod rules;
mod send_code;
pub mod sign_in;
mod username_available;
mod verify_code;

use self::guard::{few_from_one_address, own_pages};
use crate::app::App;
use axum::{
    Router,
    middleware::from_fn_with_state,
    routing::{delete, get, post, put},
};

/// Routes for people who are not signed in.
pub fn open_routes(app: &App) -> Router<App> {
    Router::new()
        .route("/auth/register", post(register::register))
        .route("/auth/login", post(login::login))
        .route("/auth/forgot-password", post(forgot_password::forgot_password))
        .route("/auth/username-available", get(username_available::username_available))
        .layer(from_fn_with_state(app.clone(), few_from_one_address))
        .route("/auth/refresh", post(refresh::refresh))
        .route("/auth/logout", post(logout::logout))
        .layer(from_fn_with_state(app.clone(), own_pages))
        .route("/verification/send", post(send_code::send))
        .route("/verification/verify", post(verify_code::verify))
}

pub fn routes() -> Router<App> {
    Router::new()
        .route("/auth/change-password", put(change_password::change_password))
        .route("/auth/account", delete(ask_deletion::start_deletion))
}
