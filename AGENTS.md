# AGENTS.md — GRust

Panduan untuk agen AI yang mengerjakan repo ini. Baca `docs/PRD.md` sebelum mengubah kode.

## Proyek
GRust = latihan menulis ulang GoJak TechOps pakai Rust, sebagai pembanding dari GLaravel (repo `git-gojak/gstack`, Laravel, sudah selesai dan tetap tayang).
Stack: Rust (edisi 2024), Axum, sqlx (PostgreSQL), Tera, deploy Railway (builder Railpack).

## Aturan wajib
1. Repo `git-gojak/gojak` dan database Neon project `gojak` (legacy, bukan `gojak-next`) **hanya dibaca**, tidak pernah disentuh dari proyek ini.
2. Database Neon `gojak-next` dipakai **bersama** GLaravel. Jangan menjalankan migrasi skema (ubah/tambah/hapus tabel atau kolom) dari GRust tanpa izin pemilik — itu akan memengaruhi GLaravel juga. Baca/tulis baris data (INSERT/UPDATE biasa) lewat tabel yang sudah ada tidak masalah.
3. Sebagian aturan bisnis (audit log, jadwal maintenance otomatis, riwayat maintenance append-only, masa pakai printer) sudah ditegakkan lewat trigger Postgres di skema `app_private` — lihat `docs/PRD.md` bagian 5. Jangan menduplikasi logika itu di Rust; cukup percaya pada database.
4. Jangan menulis rahasia (connection string, dll) ke kode atau commit. Pakai `.env` (gitignored); perbarui `.env.example` kalau ada variabel baru. Environment variable produksi diisi lewat dashboard Railway.
5. Query database selalu lewat `sqlx::query`/`query_scalar`/`query_as` dengan parameter terikat. Jangan pernah menyusun SQL dari string input pengguna.
6. Penyamaran data publik (lihat `gstack/docs/PRD.md` bagian 6 untuk aturannya — serial, nama komputer, nama pengguna) dilakukan di kode Rust (server), bukan di query mentah yang dikirim ke publik.
7. Jangan `DROP`, `TRUNCATE`, atau perintah merusak lain pada database `gojak-next` tanpa izin eksplisit pemilik.
8. Kalau perilaku yang mau ditiru dari GLaravel tidak jelas atau tidak ada di `docs/PRD.md`, baca kode GLaravel yang relevan di repo `gstack` (service/controller-nya) sebagai acuan — jangan menebak sendiri aturan bisnisnya.

## Struktur
```text
src/
  main.rs       titik masuk: baca .env, buka koneksi DB, tanam template, pasang route, jalankan server
  state.rs      AppState — dibagikan ke semua route (pool DB + mesin Tera)
  db.rs         bikin koneksi pool ke Postgres
  routes/       satu file per halaman/grup route
templates/      file .html Tera, ditanam ke binary lewat include_str! (bukan dibaca dari folder saat runtime)
docs/PRD.md     rencana fitur dan tahapan
```

## Perintah
```bash
cp .env.example .env && isi DATABASE_URL
cargo run
cargo build --locked
cargo test --locked
cargo clippy --locked -- -D warnings
cargo fmt --check
```

## Konvensi
- Nama fungsi/variabel: snake_case ala Rust. Nama kolom database lama (hasil Indonesia/legacy) dipertahankan apa adanya.
- Teks antarmuka: Bahasa Indonesia.
- Zona waktu `Asia/Jakarta`.

## Alur kerja
1. Satu fitur (lihat daftar F1–F12 di `docs/PRD.md`) = satu branch = satu PR kecil.
2. Tulis atau perbarui tes bersama kode.
3. Sebelum selesai: `cargo build`, `cargo test`, `cargo clippy -- -D warnings`, `cargo fmt --check` harus hijau (dicek otomatis lewat GitHub Actions `tes.yml`).
4. Laporkan apa yang berubah, apa yang diuji, dan apa yang belum.
5. Pemilik proyek pemula dan sering memakai HP: jelaskan dalam Bahasa Indonesia sederhana, langkah demi langkah.
