mod auth;
mod beranda;
mod kesehatan;

use axum::Router;
use axum::routing::{get, post};

use crate::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(beranda::tampilkan))
        .route("/kesehatan", get(kesehatan::periksa))
        .route("/login", get(auth::login_form).post(auth::login_submit))
        .route("/logout", post(auth::logout))
        .route(
            "/lupa-password",
            get(auth::lupa_password_form).post(auth::lupa_password_submit),
        )
        .route(
            "/reset-password",
            get(auth::reset_password_form).post(auth::reset_password_submit),
        )
}
