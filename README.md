# GRust

Latihan menulis ulang [GoJak TechOps](https://github.com/git-gojak/gojak) pakai **Rust** (framework [Axum](https://github.com/tokio-rs/axum)), sebagai pembanding dari [GLaravel](https://github.com/git-gojak/gstack) (versi Laravel, yang sudah jadi).

## Kenapa ada proyek ini
GLaravel (Laravel/PHP) sudah selesai dan tetap jalan di `glaravel.vercel.app`. Proyek ini terpisah total — repo lain, bahasa lain, platform deploy lain — supaya tidak tercampur. Database-nya **sama** (Neon "gojak-next"), karena memang cuma latihan pakai data yang sama, bukan menyaingi.

Rencana fitur dan tahapan ada di [`docs/PRD.md`](docs/PRD.md). Aturan wajib untuk yang mengerjakan (termasuk agen AI) ada di [`AGENTS.md`](AGENTS.md).

## Stack
- **Rust** + **Axum** (web framework)
- **sqlx** untuk akses PostgreSQL (query terikat/bind, bukan menyusun SQL dari input pengguna)
- **Tera** untuk template HTML (gaya mirip Jinja2/Blade)
- Database: **Neon Postgres**, project `gojak-next` (sama dengan GLaravel)
- Deploy: **Railway** (bukan Vercel — Vercel kurang cocok untuk Rust)

## Struktur
```text
src/
  main.rs       titik masuk: baca .env, buka koneksi DB, pasang route, jalankan server
  state.rs      AppState — dibagikan ke semua route (pool DB + mesin template)
  db.rs         bikin koneksi pool ke Postgres
  routes/
    mod.rs      daftar semua route
    beranda.rs  halaman utama
    kesehatan.rs  /kesehatan — dicek Railway untuk tahu server masih hidup
templates/      file .html (Tera), base.html = kerangka bersama
```

## Menjalankan di lokal
```bash
cp .env.example .env     # isi DATABASE_URL dengan punya sendiri
cargo run
```
Buka `http://localhost:8080`.

## Perintah penting
```bash
cargo build           # compile
cargo test             # jalankan tes
cargo clippy -- -D warnings   # cek saran/kesalahan gaya kode
cargo fmt              # rapikan format kode otomatis
```

## Aturan dasar (sementara, akan ditambah seiring jalan)
1. Jangan menulis rahasia (connection string, dll) ke kode atau commit — pakai `.env` (sudah di `.gitignore`), perbarui `.env.example` kalau ada variabel baru.
2. Query database selalu lewat `sqlx::query` dengan parameter terikat, jangan menyusun SQL dari string input pengguna.
3. Database Neon "gojak-next" dipakai bersama GLaravel — hati-hati kalau mengubah skema (migrasi), karena akan memengaruhi GLaravel juga.
4. Satu fitur = satu branch = satu Pull Request, ikuti pola yang sama seperti GLaravel.
5. Sebelum PR dianggap selesai: `cargo build`, `cargo test`, `cargo clippy -- -D warnings`, `cargo fmt --check` harus semua hijau (dicek otomatis lewat GitHub Actions).

## Deploy
Dihubungkan ke Railway lewat GitHub — tiap `main` diperbarui, Railway build & deploy otomatis. Environment variable (`DATABASE_URL`, dll) diisi lewat dashboard Railway, bukan di kode.
