use sqlx::PgPool;
use std::sync::Arc;
use tera::Tera;

/// Dibagikan ke semua route lewat Axum state: pool database + mesin template.
#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
    pub tera: Arc<Tera>,
}
