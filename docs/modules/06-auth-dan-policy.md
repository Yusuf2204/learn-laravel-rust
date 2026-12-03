# Modul 06 — Autentikasi Session & Otorisasi (`#[policy]`)

## Tujuan Pembelajaran
Setelah menyelesaikan modul ini, Anda diharapkan mampu:
1. Mengimplementasikan alur Register, Login, dan Logout menggunakan session guard bawaan Laravel for Rust.
2. Melindungi route dengan middleware auth dan mengambil user login via `Authenticated<User>`.
3. Menulis `#[policy]` di file model yang sama untuk memisahkan *authentication* dan *authorization*.
4. Menerapkan isolasi data antar user (multi-user) serta mengujinya dengan feature test.

## Target Proyek
Mengubah aplikasi menjadi **multi-user yang aman**:
- Halaman & handler **Register**, **Login**, dan **Logout**.
- Menambahkan kepemilikan `user_id` pada `categories`, `expenses`, dan `subscriptions`.
- Menerapkan `#[policy]` agar User A tidak bisa melihat, mengubah, atau menghapus data milik User B.
- Mengirimkan info user yang sedang login ke frontend melalui shared props di `HandleInertiaRequests`.

## Konsep Kunci (Laravel PHP → Laravel for Rust)
- `auth()->user()` → extractor `Authenticated(user): Authenticated<User>` di argumen handler.
- `app/Policies/ExpensePolicy.php` → `#[policy]` struct yang diletakkan langsung di `src/models/expense.rs` (bersama model dan factory).
- **Auth ≠ Authorization:** Login saja tidak cukup; setiap aksi pada record tertentu harus dicek kepemilikannya lewat policy/gate atau query yang di-scope ke `user.id`.
- **Cross-tenant isolation:** Pertimbangkan mengembalikan `404` dibanding `403` jika tidak ingin membocorkan keberadaan ID record milik user lain.
- **Migration tambahan:** Karena migration bersifat *forward-only*, tambahkan kolom `user_id` lewat migration baru (bukan mengubah migration lama jika sudah pernah disebar).

## Langkah Kerja (Step-by-Step)
- [ ] **Langkah 1:** Pelajari konfigurasi auth yang sudah ada di `src/app.rs` (`auth.session::<model::Users<User>>()`), `src/models/user.rs`, dan docs `authentication.md`.
- [ ] **Langkah 2:** Buat handler dan halaman Inertia untuk Register, Login, dan Logout (mengikuti pola resource-oriented, misal `sessions.rs` & `registrations.rs`).
- [ ] **Langkah 3:** Bagikan data user yang login (aman tanpa field sensitif) di `src/http/middleware/handle_inertia_requests.rs` dan tampilkan nama user + tombol logout di `AppLayout.tsx`.
- [ ] **Langkah 4:** Buat migration baru untuk menambahkan `user_id` pada tabel `categories`, `expenses`, dan `subscriptions`, lalu perbarui model & factory-nya.
- [ ] **Langkah 5:** Tambahkan `#[policy]` pada `Category`, `Expense`, dan `Subscription`, lalu ganti `#[validate(anyone)]` pada struct input menjadi `#[validate(authenticated)]` atau custom `authorize` hook.
- [ ] **Langkah 6:** Scope semua query `index` ke `user.id` dan proteksi route aplikasi dengan middleware auth.
- [ ] **Langkah 7:** Tulis feature test di `tests/auth.rs` serta perbarui test `categories`, `expenses`, dan `subscriptions` untuk memastikan:
  - Guest diarahkan ke halaman login.
  - User A tidak bisa mengakses/mengubah/menghapus data milik User B.

## Referensi Dokumentasi Framework
Baca dari folder docs `laravel-rust` & skill proyek:
- `authentication.md`
- `authorization.md`
- `.agents/skills/auth-and-authorization/SKILL.md`

## Kriteria Selesai & Verifikasi
- [ ] Alur Register, Login, dan Logout berjalan normal di browser.
- [ ] Guest tidak bisa mengakses halaman data pengeluaran/langganan.
- [ ] User A terisolasi sepenuhnya dari data User B.
- [ ] `cargo test`, `cargo clippy --all-targets`, dan `npm run types:check` lulus semua.
- [ ] Commit progres ke Git.

## Refleksi Sebelum Lanjut
1. Apa perbedaan antara *Authentication*, *Validation*, dan *Authorization* pada request lifecycle di Laravel for Rust?
2. Bagaimana cara kerja extractor `Authenticated<User>` saat request datang dari user yang belum login?
