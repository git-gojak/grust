mod db;
mod routes;
mod state;

use std::sync::Arc;

use tower_http::trace::TraceLayer;
use tracing_subscriber::EnvFilter;

use state::AppState;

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
    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(8080);

    let db = db::buat_pool(&database_url).await?;

    // Tera 2.x tidak lagi menerima pola glob langsung di `new()`, jadi tiap
    // file template didaftarkan satu-satu di sini. Tambah baris baru di sini
    // kalau nanti ada file .html baru di folder templates/.
    let mut tera_mesin = tera::Tera::new();
    tera_mesin.add_template_files([
        ("templates/base.html", Some("base.html")),
        ("templates/index.html", Some("index.html")),
    ])?;
    let tera = Arc::new(tera_mesin);

    let state = AppState { db, tera };

    let app = routes::router()
        .with_state(state)
        .layer(TraceLayer::new_for_http());

    let alamat = format!("0.0.0.0:{port}");
    let listener = tokio::net::TcpListener::bind(&alamat).await?;
    tracing::info!("GRust jalan di http://{alamat}");

    axum::serve(listener, app).await?;

    Ok(())
}
