mod beranda;
mod kesehatan;

use axum::Router;
use axum::routing::get;

use crate::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(beranda::tampilkan))
        .route("/kesehatan", get(kesehatan::periksa))
}
