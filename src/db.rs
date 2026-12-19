//! Koneksi ke database Neon "gojak-next" (sama yang dipakai GLaravel).
//! Jangan pernah menyusun SQL dari input pengguna — selalu pakai query terikat (bind).

use sqlx::postgres::{PgPool, PgPoolOptions};

pub async fn buat_pool(url: &str) -> Result<PgPool, sqlx::Error> {
    PgPoolOptions::new().max_connections(5).connect(url).await
}
