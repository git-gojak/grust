//! Pembatas percobaan sederhana (mis. login) yang disimpan di memori proses.
//! Cukup untuk proyek latihan ini; batasannya: hitungan direset kalau servernya
//! restart, dan baris lama tidak pernah dibersihkan otomatis (tidak masalah untuk
//! skala kecil). Kalau nanti dipakai sungguhan dan trafiknya besar, pindahkan ke
//! penyimpanan luar (mis. Redis).

use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

#[derive(Default)]
pub struct Pembatas {
    percobaan: Mutex<HashMap<String, Vec<Instant>>>,
}

impl Pembatas {
    pub fn new() -> Self {
        Self::default()
    }

    /// true kalau percobaan ini masih diizinkan (dan langsung dihitung),
    /// false kalau `kunci` sudah mencapai `batas` percobaan dalam `jendela` waktu terakhir.
    pub fn izinkan(&self, kunci: &str, batas: usize, jendela: Duration) -> bool {
        let sekarang = Instant::now();
        let mut peta = self.percobaan.lock().expect("lock pembatas rusak");
        let daftar = peta.entry(kunci.to_string()).or_default();
        daftar.retain(|&waktu| sekarang.duration_since(waktu) < jendela);

        if daftar.len() >= batas {
            false
        } else {
            daftar.push(sekarang);
            true
        }
    }
}
