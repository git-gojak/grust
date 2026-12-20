mod auth;
mod db;
mod render;
mod routes;
mod state;
mod throttle;

use std::sync::Arc;

use tower_http::trace::TraceLayer;
use tower_sessions::cookie::SameSite;
use tower_sessions::{Expiry, MemoryStore, SessionManagerLayer};
use tracing_subscriber::EnvFilter;

use auth::neon::NeonAuth;
use state::AppState;
use throttle::Pembatas;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // .env cuma dipakai di lokal; di Railway, environment variable diisi lewat dashboard.
    dotenvy::dotenv().ok();

    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    let database_url =
        std::env::var("DATABASE_URL").expect("DATABASE_URL belum diisi (lihat .env.example)");
    let neon_auth_url = std::env::var("NEON_AUTH_BASE_URL")
        .expect("NEON_AUTH_BASE_URL belum diisi (lihat .env.example)");
    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(8080);

    let db = db::buat_pool(&database_url).await?;
    let neon = NeonAuth::new(neon_auth_url);
    let throttle = Arc::new(Pembatas::new());

    // Isi file template ditanam langsung ke dalam binary lewat include_str!
    // (bukan dibaca dari folder templates/ saat server jalan), supaya tidak
    // tergantung di mana platform deploy (Railway dkk.) meletakkan file hasil
    // build. Tambah baris baru di sini kalau nanti ada file .html baru.
    let mut tera_mesin = tera::Tera::new();
    tera_mesin.add_raw_templates([
        ("base.html", include_str!("../templates/base.html")),
        ("index.html", include_str!("../templates/index.html")),
        (
            "auth/login.html",
            include_str!("../templates/auth/login.html"),
        ),
        (
            "auth/lupa-password.html",
            include_str!("../templates/auth/lupa-password.html"),
        ),
        (
            "auth/reset-password.html",
            include_str!("../templates/auth/reset-password.html"),
        ),
    ])?;
    let tera = Arc::new(tera_mesin);

    let state = AppState {
        db,
        tera,
        neon,
        throttle,
    };

    // Railway selalu di belakang HTTPS, jadi cookie sesi di produksi wajib "secure".
    // Di lokal (http://localhost) browser menolak cookie secure lewat http biasa,
    // makanya dimatikan kalau tidak ada tanda sedang jalan di Railway.
    let produksi = std::env::var("RAILWAY_ENVIRONMENT_NAME").is_ok();
    let session_store = MemoryStore::default();
    let session_layer = SessionManagerLayer::new(session_store)
        .with_name("grust_sesi")
        .with_same_site(SameSite::Lax)
        .with_secure(produksi)
        .with_expiry(Expiry::OnSessionEnd);

    let app = routes::router()
        .with_state(state)
        .layer(session_layer)
        .layer(TraceLayer::new_for_http());

    let alamat = format!("0.0.0.0:{port}");
    let listener = tokio::net::TcpListener::bind(&alamat).await?;
    tracing::info!("GRust jalan di http://{alamat}");

    axum::serve(listener, app).await?;

    Ok(())
}
