//! Profil Admin di tabel `public.users`. Hanya dibaca dari sini — akun dibuat/diatur
//! lewat Neon Auth, bukan dari GRust.

use sqlx::PgPool;
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct AdminProfil {
    pub id: String,
    pub nama: String,
    pub email: String,
}

/// Admin aktif dengan `auth_user_id` tertentu, kalau ada (role = Admin, is_active = true).
pub async fn aktif(db: &PgPool, auth_id: &str) -> Option<AdminProfil> {
    let auth_uuid: Uuid = auth_id.parse().ok()?;

    let baris: Option<(String, Option<String>)> = sqlx::query_as(
        "SELECT nama, email FROM users WHERE auth_user_id = $1 AND role = 'Admin' AND is_active = true",
    )
    .bind(auth_uuid)
    .fetch_optional(db)
    .await
    .ok()?;

    baris.map(|(nama, email)| AdminProfil {
        id: auth_id.to_string(),
        nama,
        email: email.unwrap_or_default(),
    })
}
