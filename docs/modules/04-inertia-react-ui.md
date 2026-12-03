# Modul 04 — Frontend Inertia v3 + React + TypeScript

## Tujuan Pembelajaran
Setelah menyelesaikan modul ini, Anda diharapkan mampu:
1. Menghubungkan handler Rust dengan halaman React/TypeScript menggunakan `inertia::render` dan `props!`.
2. Mengelola navigasi dan form submission di Inertia v3 (`useForm` / `<Form>`, error validasi, flash message).
3. Membuat layout bersama yang rapi dengan Tailwind CSS serta menjaga type-safety TypeScript.

## Target Proyek
Membangun antarmuka MVP **Subscription & Expense Tracker** yang bisa dipakai langsung dari browser:
- Layout navigasi sederhana (Dashboard / Expenses / Categories).
- Halaman **Categories**: tampilkan daftar kategori, form tambah kategori, dan tombol hapus.
- Halaman **Expenses**: ringkasan total bulan ini, tabel/daftar pengeluaran beserta badge kategori, form tambah/edit pengeluaran, dan tombol hapus.

## Konsep Kunci (Laravel PHP → Laravel for Rust)
- `Inertia::render('Expenses/Index', [...])` → `inertia::render("Expenses/Index", props! { expenses, categories, monthly_total })`.
- Shared props global (misalnya flash message atau user login nanti) diatur di `src/http/middleware/handle_inertia_requests.rs`.
- Semua halaman berada di `resources/js/pages/` dengan ekstensi `.tsx`.

## Langkah Kerja (Step-by-Step)
- [ ] **Langkah 1:** Pelajari `resources/js/app.tsx`, `resources/js/pages/Welcome.tsx`, dan `src/http/middleware/handle_inertia_requests.rs`.
- [ ] **Langkah 2:** Buat komponen layout bersama (misalnya `resources/js/layouts/AppLayout.tsx`) dengan navigasi ke halaman Expenses dan Categories.
- [ ] **Langkah 3:** Definisikan tipe TypeScript untuk `Category` dan `Expense` (misalnya di `resources/js/types/`).
- [ ] **Langkah 4:** Buat halaman `resources/js/pages/Categories/Index.tsx` (daftar + form tambah + hapus) dan hubungkan dari `categories::index`.
- [ ] **Langkah 5:** Buat halaman `resources/js/pages/Expenses/Index.tsx` (ringkasan total + daftar + form tambah/edit + hapus) dan hubungkan dari `expenses::index`.
- [ ] **Langkah 6:** Tampilkan pesan error validasi dari backend di bawah field form yang sesuai, serta flash message sukses jika ada.
- [ ] **Langkah 7:** Uji langsung di browser (`laravel dev`) dan pastikan semua alur CRUD berjalan mulus tanpa reload halaman penuh.

## Referensi Dokumentasi Framework
Baca dari folder docs `laravel-rust` & skill proyek:
- `inertia.md`
- `.agents/skills/inertia-frontend/SKILL.md`

## Kriteria Selesai & Verifikasi
- [ ] Seluruh alur CRUD kategori dan pengeluaran berjalan mulus di browser.
- [ ] `npm run types:check` lulus tanpa error TypeScript.
- [ ] `npm run check` lulus lint/format frontend.
- [ ] `cargo test` tetap lulus semua (termasuk assert komponen Inertia jika ditambahkan).
- [ ] Commit progres ke Git.

## Refleksi Sebelum Lanjut
1. Bagaimana data struct Rust dari `props!` diserialisasi ke props TypeScript di React?
2. Apa keuntungan menyimpan shared props di `HandleInertiaRequests` dibanding mengirimkannya manual di setiap handler?
