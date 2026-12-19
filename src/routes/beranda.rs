use axum::extract::State;
use axum::http::StatusCode;
use axum::response::{Html, IntoResponse};
use serde_json::json;
use tera::Context;

use crate::state::AppState;

/// Halaman beranda: cuma menunjukkan jumlah komputer & printer aktif,
/// sekaligus membuktikan koneksi ke database "gojak-next" sungguhan.
pub async fn tampilkan(State(state): State<AppState>) -> impl IntoResponse {
    let jumlah_komputer: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM computers_public_data")
        .fetch_one(&state.db)
        .await
        .unwrap_or(0);

    let jumlah_printer: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM printers_public_data")
        .fetch_one(&state.db)
        .await
        .unwrap_or(0);

    let mut ctx = Context::new();
    ctx.insert("jumlah_komputer", &jumlah_komputer);
    ctx.insert("jumlah_printer", &jumlah_printer);

    match state.tera.render("index.html", &ctx) {
        Ok(html) => Html(html).into_response(),
        Err(err) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Html(format!("Galat template: {}", json!(err.to_string()))),
        )
            .into_response(),
    }
}
