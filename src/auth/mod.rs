//! Autentikasi Admin: sesi disimpan di cookie (lewat tower-sessions), kata sandi
//! diverifikasi oleh Neon Auth (lihat `neon.rs`) dan status Admin aktif dicek di
//! tabel `users` (lihat `admin.rs`). Password tidak pernah disimpan di GRust.

pub mod admin;
pub mod neon;

use axum::http::HeaderMap;
use serde::{Deserialize, Serialize};
use tower_sessions::Session;

/// Kunci dipakai menyimpan data Admin yang login di dalam sesi.
pub const KUNCI_SESI: &str = "admin";

/// Apa yang disimpan di sesi setelah login berhasil.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SesiAdmin {
    pub id: String,
    pub nama: String,
    pub email: String,
    /// Cookie sesi Neon Auth, dipakai lagi saat logout atau ganti password.
    pub neon_cookie: String,
}

/// Admin yang sedang login lewat sesi ini, kalau ada.
pub async fn sesi_sekarang(session: &Session) -> Option<SesiAdmin> {
    session.get(KUNCI_SESI).await.ok().flatten()
}

/// Alamat asal (scheme + host) permintaan ini. Dikirim sebagai header Origin ke
/// Neon Auth, yang memeriksanya terhadap daftar domain terpercaya (trusted origins).
pub fn origin_dari(headers: &HeaderMap) -> String {
    let proto = headers
        .get("x-forwarded-proto")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("http");
    let host = headers
        .get("host")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("localhost");

    format!("{proto}://{host}")
}

/// IP pengunjung, dari header X-Forwarded-For (selalu diisi oleh Railway).
/// Kalau tidak ada header itu (mis. uji coba lokal langsung), pembatas percobaan
/// tetap jalan berdasarkan email saja.
pub fn ip_dari(headers: &HeaderMap) -> String {
    headers
        .get("x-forwarded-for")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.split(',').next())
        .map(|s| s.trim().to_string())
        .unwrap_or_else(|| "tidak-diketahui".to_string())
}
