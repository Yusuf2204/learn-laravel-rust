# Modul 01 — Pengenalan Struktur & Alur Request Laravel for Rust

## Tujuan Pembelajaran
Setelah menyelesaikan modul ini, Anda diharapkan mampu:
1. Menjelaskan peran masing-masing folder dan file utama di proyek Laravel for Rust serta padanannya di Laravel PHP.
2. Menelusuri alur satu HTTP request dari `src/app.rs` → `src/routes/web.rs` → handler → response Inertia/JSON.
3. Membuat route dan handler sederhana sendiri serta memverifikasinya lewat CLI dan feature test.

## Target Proyek
- Memahami kerangka starter app yang sudah berjalan di lokal.
- Membuat endpoint kesehatan/eksperimen sederhana (misalnya halaman `/dashboard` placeholder atau endpoint `/api/ping`) dan mengujinya dengan `#[laravel::test]`.

## Konsep Kunci (Laravel PHP → Laravel for Rust)
- `bootstrap/app.php` → `src/app.rs` (`Application::configure()`).
- `routes/web.php` & `routes/api.php` → `src/routes/web.rs` & `src/routes/api.rs`.
- Controller class → module fungsi `async` di `src/http/handlers/`.
- Exception di PHP → `laravel::Result<T>` dan operator `?` di Rust.
- `config/*.php` → typed struct di `src/config/`.

## Langkah Kerja (Step-by-Step)
- [x] **Langkah 1:** Baca dan pahami alur boot aplikasi di `src/main.rs` dan `src/app.rs`.
- [x] **Langkah 2:** Baca `src/routes/web.rs`, `src/http/handlers/welcome.rs`, dan `resources/js/pages/Welcome.tsx` untuk melihat bagaimana Inertia menghubungkan backend Rust dan React.
- [x] **Langkah 3:** Jalankan `laravel route:list` untuk melihat daftar route yang terdaftar.
- [x] **Langkah 4:** Baca `tests/welcome.rs` dan jalankan `cargo test` untuk melihat cara kerja feature test bawaan.
- [x] **Langkah 5 (Praktik Mandiri):** Buat 1 route uji coba baru di `src/routes/web.rs` (misalnya `GET /dashboard`) yang mengarah ke handler baru di `src/http/handlers/dashboard.rs` dan mengembalikan response sederhana (teks/JSON atau halaman Inertia).
- [x] **Langkah 6:** Tambahkan 1 test di `tests/` untuk memastikan route baru tersebut mengembalikan status `200`.

## Referensi Dokumentasi Framework
Gunakan script `.agents/skills/writing-laravel-rust-apps/scripts/docs-path.sh`, lalu baca:
- `structure.md`
- `routing.md`
- `handlers.md`

## Kriteria Selesai & Verifikasi
- [x] Route baru muncul saat menjalankan `laravel route:list`.
- [x] Bisa diakses melalui browser/curl dengan status `200`.
- [x] `cargo test` lulus semua.
- [x] `cargo clippy --all-targets` bersih tanpa warning.
- [ ] Perubahan di-commit ke Git (`git commit -m "modul-01: explore structure and first route"`).

## Refleksi Sebelum Lanjut
1. Apa perbedaan utama antara Controller di Laravel PHP dengan Handler di Laravel for Rust?
2. Bagaimana `src/app.rs` mendaftarkan routes, middleware, dan migrations?
