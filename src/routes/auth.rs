use std::time::Duration;

use axum::Form;
use axum::extract::{Query, State};
use axum::http::HeaderMap;
use axum::response::{IntoResponse, Redirect, Response};
use serde::Deserialize;
use tera::Context;
use tower_sessions::cookie::time::Duration as DurasiCookie;
use tower_sessions::{Expiry, Session};

use crate::auth::{self, KUNCI_SESI, SesiAdmin, admin, ip_dari, origin_dari};
use crate::render::render;
use crate::state::AppState;

const BATAS_LOGIN_EMAIL: usize = 5;
const BATAS_LOGIN_IP: usize = 20;
const BATAS_RESET: usize = 5;
const JENDELA_SATU_MENIT: Duration = Duration::from_secs(60);

pub async fn login_form(session: Session, State(state): State<AppState>) -> Response {
    if auth::sesi_sekarang(&session).await.is_some() {
        return Redirect::to("/").into_response();
    }

    render(&state.tera, "auth/login.html", &Context::new())
}

#[derive(Deserialize)]
pub struct LoginInput {
    email: String,
    password: String,
    #[serde(default)]
    ingat: Option<String>,
}

pub async fn login_submit(
    State(state): State<AppState>,
    session: Session,
    headers: HeaderMap,
    Form(data): Form<LoginInput>,
) -> Response {
    let email = data.email.trim().to_lowercase();
    let ingat = matches!(data.ingat.as_deref(), Some("on") | Some("1") | Some("true"));
    let ip = ip_dari(&headers);
    let origin = origin_dari(&headers);

    let boleh = state.throttle.izinkan(
        &format!("login|{email}|{ip}"),
        BATAS_LOGIN_EMAIL,
        JENDELA_SATU_MENIT,
    ) && state.throttle.izinkan(
        &format!("login-ip|{ip}"),
        BATAS_LOGIN_IP,
        JENDELA_SATU_MENIT,
    );

    if !boleh {
        return galat_login(&state, "Terlalu banyak percobaan. Coba lagi 1 menit lagi.");
    }

    if email.is_empty() || data.password.is_empty() {
        return galat_login(&state, "Email dan password wajib diisi.");
    }

    let masuk = match state
        .neon
        .masuk(&email, &data.password, ingat, &origin)
        .await
    {
        Ok(masuk) => masuk,
        Err(kode) => {
            let pesan = match kode {
                400 | 401 => "Email atau password salah.",
                429 => "Terlalu banyak percobaan. Coba lagi sebentar.",
                _ => "Layanan login sedang bermasalah. Coba lagi nanti.",
            };
            return galat_login(&state, pesan);
        }
    };

    let Some(profil) = admin::aktif(&state.db, &masuk.id).await else {
        state.neon.keluar(&masuk.cookie, &origin).await;
        return galat_login(&state, "Akun ini tidak memiliki akses Admin aktif.");
    };

    session.set_expiry(Some(if ingat {
        Expiry::OnInactivity(DurasiCookie::days(7))
    } else {
        Expiry::OnSessionEnd
    }));

    let sesi = SesiAdmin {
        id: profil.id,
        nama: profil.nama,
        email: profil.email,
        neon_cookie: masuk.cookie,
    };

    if session.insert(KUNCI_SESI, sesi).await.is_err() {
        return galat_login(&state, "Gagal menyimpan sesi. Coba lagi.");
    }

    Redirect::to("/").into_response()
}

pub async fn logout(
    State(state): State<AppState>,
    session: Session,
    headers: HeaderMap,
) -> Response {
    if let Some(sesi) = auth::sesi_sekarang(&session).await {
        state
            .neon
            .keluar(&sesi.neon_cookie, &origin_dari(&headers))
            .await;
    }

    let _ = session.flush().await;

    Redirect::to("/").into_response()
}

fn galat_login(state: &AppState, pesan: &str) -> Response {
    let mut ctx = Context::new();
    ctx.insert("galat", pesan);
    render(&state.tera, "auth/login.html", &ctx)
}

#[derive(Deserialize)]
pub struct TokenQuery {
    token: Option<String>,
}

pub async fn lupa_password_form(State(state): State<AppState>) -> Response {
    render(&state.tera, "auth/lupa-password.html", &Context::new())
}

#[derive(Deserialize)]
pub struct LupaPasswordInput {
    email: String,
}

pub async fn lupa_password_submit(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(data): Form<LupaPasswordInput>,
) -> Response {
    let ip = ip_dari(&headers);
    let origin = origin_dari(&headers);

    if !state
        .throttle
        .izinkan(&format!("reset|{ip}"), BATAS_RESET, JENDELA_SATU_MENIT)
    {
        return pesan_lupa_password(
            &state,
            None,
            Some("Terlalu banyak percobaan. Coba lagi sebentar."),
        );
    }

    let email = data.email.trim().to_lowercase();
    if !email.is_empty() {
        let tujuan = format!("{origin}/reset-password");
        state.neon.minta_reset(&email, &tujuan, &origin).await;
    }

    // Pesan sama saja baik email itu terdaftar atau tidak, supaya tidak bisa dipakai
    // menebak email mana yang punya akun Admin.
    pesan_lupa_password(
        &state,
        Some("Kalau email itu terdaftar, tautan reset password sudah dikirim."),
        None,
    )
}

fn pesan_lupa_password(state: &AppState, pesan: Option<&str>, galat: Option<&str>) -> Response {
    let mut ctx = Context::new();
    if let Some(pesan) = pesan {
        ctx.insert("pesan", pesan);
    }
    if let Some(galat) = galat {
        ctx.insert("galat", galat);
    }
    render(&state.tera, "auth/lupa-password.html", &ctx)
}

pub async fn reset_password_form(
    State(state): State<AppState>,
    Query(q): Query<TokenQuery>,
) -> Response {
    let mut ctx = Context::new();
    ctx.insert("token", &q.token.unwrap_or_default());
    render(&state.tera, "auth/reset-password.html", &ctx)
}

#[derive(Deserialize)]
pub struct ResetPasswordInput {
    token: String,
    password: String,
    password_confirmation: String,
}

pub async fn reset_password_submit(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(data): Form<ResetPasswordInput>,
) -> Response {
    let origin = origin_dari(&headers);

    if data.password.len() < 8 {
        return galat_reset(&state, &data.token, "Password minimal 8 karakter.");
    }

    if data.password != data.password_confirmation {
        return galat_reset(&state, &data.token, "Konfirmasi password tidak cocok.");
    }

    let status = state.neon.reset(&data.token, &data.password, &origin).await;

    if !(200..300).contains(&status) {
        let pesan = match status {
            400 | 401 => "Tautan reset tidak valid atau sudah kedaluwarsa.",
            _ => "Layanan sedang bermasalah. Coba lagi nanti.",
        };
        return galat_reset(&state, &data.token, pesan);
    }

    Redirect::to("/login").into_response()
}

fn galat_reset(state: &AppState, token: &str, pesan: &str) -> Response {
    let mut ctx = Context::new();
    ctx.insert("token", token);
    ctx.insert("galat", pesan);
    render(&state.tera, "auth/reset-password.html", &ctx)
}
