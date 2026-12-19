# PRD — GRust

Versi 1.0 · 20 Desember 2026 · Status: draf untuk disetujui pemilik

Acuan utama: **GLaravel** (repo `git-gojak/gstack`, sudah selesai dan tayang di `glaravel.vercel.app`) — bukan aplikasi JavaScript asli (`git-gojak/gojak`) secara langsung, karena semua keputusan/perbedaan di aplikasi asli (lihat `gstack/docs/PRD.md` bagian 9) sudah diputuskan dan dikerjakan di GLaravel. GRust tinggal meniru perilaku GLaravel, memakai bahasa dan framework berbeda.

## 1. Ringkasan

GRust adalah **latihan menulis ulang** GoJak TechOps (aplikasi inventaris dan maintenance komputer/printer) dari Laravel ke **Rust (Axum) + Tera + sqlx**, memakai database Neon **yang sama** (`gojak-next`) dengan GLaravel. Tujuannya belajar dan membandingkan stack, bukan menggantikan GLaravel — GLaravel tetap jalan dan tetap jadi aplikasi yang "benar-benar dipakai".

## 2. Tujuan dan batasan

**Tujuan**
- Fitur-fitur utama GLaravel bisa ditiru perilakunya di Rust, satu per satu, sebagai latihan.
- Setiap fitur yang ditiru benar-benar nyambung ke database `gojak-next` yang sungguhan (bukan data contoh).
- Tetap nyaman dipakai di HP (dark/light), walau tampilannya boleh lebih sederhana dari GLaravel.

**Bukan tujuan**
- Menyaingi atau menggantikan GLaravel. Keduanya boleh hidup berdampingan.
- Meniru 100% tampilan Blade+Tailwind GLaravel pakai Tera — cukup fungsinya yang sama, gaya visual boleh lebih sederhana.
- Impor data terpisah (Tahap 3 di GLaravel) — **tidak relevan di sini**, karena GRust memakai database yang **sama persis** dengan GLaravel, bukan salinan baru.

**Batasan**
- Database `gojak-next` dipakai **bersama** GLaravel. Satu database, dua aplikasi. Lihat bagian 7 soal apa yang sudah aman karena ditegakkan di database itu sendiri, dan apa yang masih jadi tanggung jawab aplikasi.
- Repo dan database legacy (`git-gojak/gojak`, project Neon "gojak") tetap **tidak boleh disentuh sama sekali** dari proyek ini juga.

## 3. Pengguna

Sama seperti GLaravel: Publik (tanpa login, data disamarkan) dan Admin (email+password, akses penuh). Lihat `gstack/docs/PRD.md` bagian 3 untuk rincian — tidak diulang di sini karena identik.

## 4. Teknologi

| Bagian | GLaravel | GRust |
|---|---|---|
| Bahasa | PHP 8.3+ | Rust (edisi 2024) |
| Framework web | Laravel 13 | Axum |
| Template | Blade | Tera |
| Database | Neon PostgreSQL (`gojak-next`) | Neon PostgreSQL (`gojak-next`, **sama**) |
| Akses DB | Eloquent | sqlx (query terikat/bind) |
| Login | Neon Auth + sesi Laravel | Neon Auth + `tower-sessions` |
| CSS | Tailwind v4 | Tailwind v4 (dipakai sebagai CSS saja, tanpa build Blade) atau CSS tangan — diputuskan saat mulai F6 |
| Ikon | Tabler Icons (Blade package) | Tabler Icons (SVG langsung di template Tera) |
| PDF | `laravel-dompdf` | pustaka PDF Rust (dipilih saat mengerjakan F7/F9) |
| Hosting | Vercel (container FrankenPHP) | Railway (builder Railpack) |
| CI | GitHub Actions (`tes.yml`) | GitHub Actions (`tes.yml`) — sudah ada |

## 5. Apa yang sudah ditegakkan di database (penting!)

Karena GRust memakai database yang sama dengan GLaravel, sebagian aturan bisnis lama **masih aktif sebagai trigger Postgres** (skema `app_private`), bukan cuma logika di aplikasi PHP. Sudah dicek langsung (20 Des 2026):

| Trigger | Tabel | Fungsi | Artinya untuk GRust |
|---|---|---|---|
| `a1`, `a2`, `a3` | computers, printers, maintenance | `app_private.audit()` | Pencatatan `activity_logs` otomatis oleh database — GRust **tidak perlu** menulis ulang logika audit ini sendiri. |
| `sched` | maintenance (INSERT) | `app_private.set_schedule()` | Jadwal maintenance berikutnya (komputer 6 bulan, printer 3 bulan) dihitung otomatis oleh database saat insert. |
| `lock` | maintenance (UPDATE/DELETE) | `app_private.no_change()` | Riwayat maintenance **append-only** sudah ditegakkan di database — GRust tidak bisa mengubah/menghapus riwayat walau ada bug di kode Rust-nya. |
| `mp` | printers | `app_private.set_mp()` | Masa Pakai printer dihitung otomatis oleh database saat insert/update. |
| `u1`, `u2` | computers, printers | `app_private.set_updated_at()` | `updated_at` diisi otomatis. |

**Konsekuensi**: GRust tidak perlu menduplikasi aturan di atas di kode Rust — cukup panggil `INSERT`/`UPDATE` biasa lewat sqlx, database yang menjaga konsistensinya, sama seperti saat GLaravel menulis. Yang **masih** jadi tanggung jawab aplikasi (harus ditulis ulang di Rust, karena ini logika tampilan/keputusan, bukan integritas data): penyamaran data publik (F-masking), evaluasi kelayakan perangkat (F8), perhitungan pengajuan tinta (F9), dan validasi form sebelum data dikirim ke database.

## 6. Kebutuhan fungsional dan tahapan

Fitur mengikuti penomoran yang sama dengan GLaravel (`gstack/docs/PRD.md` bagian 5) supaya mudah dibandingkan. Dikerjakan **satu per satu**, urut, bukan sekaligus:

| # | Fitur | Status | Tahap |
|---|---|---|---|
| F0 | Kerangka proyek, koneksi database, `/kesehatan`, halaman beranda (hitung komputer & printer) | **Selesai**, tayang di Railway | 0 |
| F1 | Autentikasi (Neon Auth, sesi, throttle login) | Belum | 1 |
| F2 | Dashboard (kartu ringkasan, jadwal, aktivitas, kondisi) | Belum | 1 |
| F3 | Inventaris komputer (CRUD Admin, daftar+cari+urut+paginasi publik) | Belum | 1 |
| F4 | Inventaris printer | Belum | 1 |
| F5 | Maintenance (catat, riwayat append-only) | Belum | 1 |
| F6 | Tema dark & light, palet Netral, ikon Tabler | Belum | 1 |
| F7 | QR (cetak stiker PDF, pindai kamera) | Belum | 2 |
| F8 | Evaluasi perangkat | Belum | 2 |
| F9 | Pengajuan tinta | Belum | 2 |
| F10 | Hardware Scanner | Belum | 2 |
| F11 | Panduan | Belum | 2 |
| F12 | PWA | Belum (opsional) | 2 |

Penyamaran data publik (bagian 6 di PRD GLaravel) berlaku sama persis di GRust, dan dilakukan di sisi server (kode Rust), bukan di database maupun di browser.

## 7. Kebutuhan non-fungsional

- Keamanan: validasi di server, rahasia hanya lewat environment variable Railway (tidak pernah di kode/commit), query selalu terikat (bind) lewat sqlx.
- Mobile dulu: layar 360 px tanpa geser samping, tema dark/light sesuai preferensi perangkat.
- Bahasa antarmuka Indonesia; zona waktu `Asia/Jakarta`.
- Setiap fitur baru: `cargo build`, `cargo test`, `cargo clippy -- -D warnings`, `cargo fmt --check` harus hijau (CI `tes.yml`) sebelum dianggap selesai.

## 8. Ukuran keberhasilan

- Untuk setiap fitur yang ditiru: hasil di GRust sama dengan hasil di GLaravel untuk data yang sama (dicek berdampingan, bukan tebak-tebakan).
- Tidak ada data sensitif publik yang bocor (sama seperti syarat GLaravel).
- Tidak pernah mengubah skema database dengan cara yang merusak GLaravel (lihat AGENTS.md aturan 3).

## 9. Pertanyaan terbuka

1. Sampai Tahap berapa GRust akan dikerjakan (1 saja, atau sampai 2 juga)? — belum diputuskan, dikerjakan bertahap sambil jalan.
2. Kalau nanti GRust butuh mengubah skema (migrasi) — bagaimana urutannya dengan GLaravel supaya tidak bentrok? Untuk saat ini: **hindari migrasi skema dari GRust**, cukup baca/tulis ke tabel yang sudah ada.
