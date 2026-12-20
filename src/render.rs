//! Satu cara render Tera -> HTML yang dipakai semua route, biar tidak ditulis
//! berulang-ulang di tiap handler.

use axum::http::StatusCode;
use axum::response::{Html, IntoResponse, Response};
use tera::{Context, Tera};

pub fn render(tera: &Tera, nama: &str, ctx: &Context) -> Response {
    match tera.render(nama, ctx) {
        Ok(html) => Html(html).into_response(),
        Err(err) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Html(format!("Galat template: {err}")),
        )
            .into_response(),
    }
}
