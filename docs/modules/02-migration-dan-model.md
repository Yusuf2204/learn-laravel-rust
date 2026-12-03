# Modul 02 — Database, Forward-Only Migration & Model

## Tujuan Pembelajaran
Setelah menyelesaikan modul ini, Anda diharapkan mampu:
1. Membuat dan menjalankan migration *forward-only* di Laravel for Rust.
2. Mendefinisikan model dengan macro `#[model]`, tipe kolom (termasuk nullable `Option<T>`, default `#[default]`, dan `Timestamp`).
3. Membangun relasi `#[belongs_to]` dan `#[has_many]` serta memahami alasan tidak adanya *lazy loading*.
4. Membuat `#[factory]` di dalam file model yang sama untuk kebutuhan testing.

## Target Proyek
Membangun fondasi database untuk fitur pencatatan pengeluaran:
- Tabel & Model **`Category`**: `id`, `name`, `slug` (unik), `color` (opsional), `created_at`, `updated_at`.
- Tabel & Model **`Expense`**: `id`, `category_id` (foreign key ke `categories`), `title`, `amount`, `spent_at`, `notes` (opsional), `created_at`, `updated_at`.

## Konsep Kunci (Laravel PHP → Laravel for Rust)
- **Migration forward-only:** Tidak ada fungsi `down()`. Migration ditulis sebagai file Rust di `database/migrations/` dan dikompilasi ke binary.
- **Satu file per model domain:** Model, enum terkait, policy, dan factory diletakkan di satu file `src/models/<model>.rs` (lihat contoh `src/models/user.rs`).
- **Typed columns:** Query memakai kolom bertipe (`Expense::amount.gt(...)`) sehingga typo langsung ketahuan saat compile.
- **No lazy loading:** Relasi tidak pernah dimuat diam-diam; harus eksplisit dengan `.with(...)` atau query langsung dari relasi.
- **Tipe nominal uang (`amount`):** Diskusikan dengan mentor apakah memakai `i64` (satuan terkecil seperti rupiah bulat/sen) atau `Decimal` sesuai kebutuhan proyek.

## Langkah Kerja (Step-by-Step)
- [x] **Langkah 1:** Periksa contoh bawaan di `database/migrations/0001_01_01_000000_create_users_table.rs` dan `src/models/user.rs`.
- [x] **Langkah 2:** Buat migration `create_categories_table` menggunakan `laravel make:migration create_categories_table` dan definisikan kolom-kolomnya.
- [x] **Langkah 3:** Buat migration `create_expenses_table` dengan foreign key `category_id` dan index yang relevan (misalnya `spent_at` atau `["category_id", "spent_at"]`).
- [x] **Langkah 4:** Jalankan `laravel migrate` dan pastikan tabel terbentuk di PostgreSQL.
- [x] **Langkah 5:** Buat `src/models/category.rs` (`Category` + relasi `HasMany<Expense>` + `CategoryFactory`) dan daftarkan di `src/models/mod.rs`.
- [x] **Langkah 6:** Buat `src/models/expense.rs` (`Expense` + relasi `BelongsTo<Category>` + `ExpenseFactory`) dan daftarkan di `src/models/mod.rs`.
- [x] **Langkah 7:** Tulis 1 test sederhana untuk membuat `Category` dan `Expense` menggunakan factory serta memuat relasi dengan `.with(...)`.

## Referensi Dokumentasi Framework
Baca dari folder docs `laravel-rust`:
- `migrations.md` & `schema.md`
- `models.md` & `model-relationships.md`
- `factories.md`

## Kriteria Selesai & Verifikasi
- [x] `laravel migrate:fresh` berjalan bersih tanpa error.
- [x] Model `Category` dan `Expense` beserta relasi dan factory terkompilasi bersih.
- [x] `cargo test` lulus (termasuk test pembuatan data via factory + eager loading).
- [x] `cargo clippy --all-targets` bersih.
- [ ] Commit progres ke Git.

## Refleksi Sebelum Lanjut
1. Mengapa Laravel for Rust memilih migration *forward-only* tanpa `down()`?
2. Mengapa `#[model]` melarang *lazy loading* pada relasi, dan bagaimana dampaknya terhadap performa (masalah N+1)?
