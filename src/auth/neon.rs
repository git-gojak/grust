//! Penghubung ke Neon Auth (Better Auth). Password tidak pernah disimpan di GRust —
//! setiap permintaan langsung diteruskan ke Neon Auth, GRust hanya meneruskan
//! cookie sesi yang dibalas.

use std::time::Duration;

use reqwest::Client;
use serde_json::{Value, json};

#[derive(Clone)]
pub struct NeonAuth {
    client: Client,
    base_url: String,
}

/// Hasil login yang berhasil.
pub struct HasilMasuk {
    pub id: String,
    pub cookie: String,
}

impl NeonAuth {
    pub fn new(base_url: String) -> Self {
        let client = Client::builder()
            .timeout(Duration::from_secs(10))
            .build()
            .expect("gagal membuat HTTP client untuk Neon Auth");

        Self { client, base_url }
    }

    /// Kode HTTP dikembalikan langsung kalau gagal (dipetakan ke pesan di route).
    pub async fn masuk(
        &self,
        email: &str,
        password: &str,
        ingat: bool,
        origin: &str,
    ) -> Result<HasilMasuk, u16> {
        let balasan = self
            .kirim(
                origin,
                "sign-in/email",
                json!({
                    "email": email,
                    "password": password,
                    "rememberMe": ingat,
                }),
                None,
            )
            .await
            .map_err(|_| 503u16)?;

        let status = balasan.status().as_u16();
        let cookie = Self::cookie_sesi(&balasan);

        if !(200..300).contains(&status) {
            return Err(status);
        }

        let body: Value = balasan.json().await.map_err(|_| 503u16)?;
        let id = body
            .get("user")
            .and_then(|u| u.get("id"))
            .and_then(Value::as_str)
            .map(str::to_string);

        match (id, cookie) {
            (Some(id), Some(cookie)) => Ok(HasilMasuk { id, cookie }),
            _ => Err(503),
        }
    }

    pub async fn keluar(&self, cookie: &str, origin: &str) {
        let _ = self
            .kirim(origin, "sign-out", json!({}), Some(cookie))
            .await;
    }

    pub async fn minta_reset(&self, email: &str, tujuan: &str, origin: &str) -> u16 {
        self.kirim(
            origin,
            "request-password-reset",
            json!({ "email": email, "redirectTo": tujuan }),
            None,
        )
        .await
        .map(|r| r.status().as_u16())
        .unwrap_or(503)
    }

    pub async fn reset(&self, token: &str, baru: &str, origin: &str) -> u16 {
        self.kirim(
            origin,
            "reset-password",
            json!({ "token": token, "newPassword": baru }),
            None,
        )
        .await
        .map(|r| r.status().as_u16())
        .unwrap_or(503)
    }

    async fn kirim(
        &self,
        origin: &str,
        jalur: &str,
        data: Value,
        cookie: Option<&str>,
    ) -> reqwest::Result<reqwest::Response> {
        let url = format!("{}/{}", self.base_url.trim_end_matches('/'), jalur);
        let mut permintaan = self.client.post(url).header("Origin", origin).json(&data);

        if let Some(cookie) = cookie {
            permintaan = permintaan.header("Cookie", cookie);
        }

        let balasan = permintaan.send().await?;

        if balasan.status().as_u16() == 403 || balasan.status().is_server_error() {
            // Hanya kode galat yang dicatat; isi permintaan (password) tidak pernah di-log.
            tracing::warn!(jalur, status = %balasan.status(), "Neon Auth menolak permintaan");
        }

        Ok(balasan)
    }

    fn cookie_sesi(balasan: &reqwest::Response) -> Option<String> {
        let potongan: Vec<String> = balasan
            .headers()
            .get_all(reqwest::header::SET_COOKIE)
            .iter()
            .filter_map(|v| v.to_str().ok())
            .map(|baris| baris.split(';').next().unwrap_or("").trim().to_string())
            .filter(|pasangan| pasangan.contains("session_token="))
            .collect();

        if potongan.is_empty() {
            None
        } else {
            Some(potongan.join("; "))
        }
    }
}
