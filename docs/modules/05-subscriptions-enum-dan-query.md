# Modul 05 — Langganan (Subscriptions), Rust Enum & Typed Query/Filter

## Tujuan Pembelajaran
Setelah menyelesaikan modul ini, Anda diharapkan mampu:
1. Menggunakan Rust `enum` sebagai tipe kolom di `#[model]` (pengganti PHP Backed Enum di Eloquent).
2. Menerapkan query string filtering dengan `#[laravel::query]` dan `Query<T>`.
3. Menerapkan pagination dengan urutan deterministik (`order_by` + tie-breaker `id`).
4. Memisahkan logika domain yang berulang atau kompleks ke fungsi aksi di `src/actions/` atau method di model.

## Target Proyek
Menambahkan fitur inti kedua: **Manajemen Langganan (Subscriptions)**:
- Tabel & Model **`Subscription`**: `id`, `category_id`, `name`, `amount`, `billing_cycle` (`Monthly` / `Yearly`), `next_billing_date`, `status` (`Active` / `Paused` / `Cancelled`), `notes`, timestamps.
- Halaman & handler `subscriptions` dengan:
  - Perhitungan estimasi total biaya **bulanan** dan **tahunan** (dari langganan yang `Active`).
  - Filter berdasarkan `status`, `category_id`, atau kata kunci pencarian (`Query<T>`).
  - Pagination daftar langganan & pengeluaran.
  - Penandaan visual untuk langganan yang akan jatuh tempo dalam beberapa hari ke depan.

## Konsep Kunci (Laravel PHP → Laravel for Rust)
- PHP `enum BillingCycle: string` → Rust `enum BillingCycle { Monthly, Yearly }` di dalam file `src/models/subscription.rs`.
- `$request->query('status')` → `#[laravel::query]` struct + `Query(filters): Query<SubscriptionFilters>`.
- **Deterministic pagination:** Selalu pasangkan `.paginate(...)` dengan `.order_by(...)` yang deterministik (tambahkan tie-breaker unik seperti `Subscription::id.desc()`).
- **Sub-resource / Action:** Jika ada operasi khusus seperti *pause/resume* langganan atau *mark as paid* (memajukan `next_billing_date` sekaligus mencatat `Expense`), pertimbangkan membuat sub-resource handler atau action function di `src/actions/`.

## Langkah Kerja (Step-by-Step)
- [ ] **Langkah 1:** Buat migration `create_subscriptions_table` dengan index pada `status` dan `next_billing_date`, lalu jalankan `laravel migrate`.
- [ ] **Langkah 2:** Buat `src/models/subscription.rs` lengkap dengan enum `BillingCycle`, enum `SubscriptionStatus`, model `Subscription`, relasi `BelongsTo<Category>`, method helper perhitungan biaya bulanan, dan `SubscriptionFactory`.
- [ ] **Langkah 3:** Buat `src/http/handlers/subscriptions.rs` (`index`, `store`, `update`, `destroy`) dengan `Query<SubscriptionFilters>` untuk filter & pagination.
- [ ] **Langkah 4:** (Opsional/Tantangan) Tambahkan fitur "Bayar / Catat Tagihan" yang memajukan `next_billing_date` sesuai `billing_cycle` dan membuat record `Expense` baru dalam satu transaksi database.
- [ ] **Langkah 5:** Buat halaman Inertia React `resources/js/pages/Subscriptions/Index.tsx` lengkap dengan ringkasan estimasi biaya bulanan/tahunan, filter, dan form CRUD.
- [ ] **Langkah 6:** Tambahkan link navigasi `Subscriptions` di `AppLayout.tsx`.
- [ ] **Langkah 7:** Tulis feature test di `tests/subscriptions.rs` (CRUD, filter status/kategori, kalkulasi biaya, dan pagination).

## Referensi Dokumentasi Framework
Baca dari folder docs `laravel-rust`:
- `database.md` (bagian Enums & Dates)
- `queries.md` & `pagination.md`
- `validation.md` (bagian query structs)

## Kriteria Selesai & Verifikasi
- [ ] CRUD, filter, dan pagination langganan berjalan mulus di browser.
- [ ] Estimasi biaya bulanan & tahunan akurat (hanya menghitung langganan `Active`, dan membagi 12 untuk siklus `Yearly` atau mengalikan 12 untuk `Monthly`).
- [ ] `cargo test`, `cargo clippy --all-targets`, dan `npm run types:check` lulus semua.
- [ ] Commit progres ke Git.

## Refleksi Sebelum Lanjut
1. Mengapa pagination sebaiknya selalu memiliki `ORDER BY` yang deterministik dengan tie-breaker seperti `id`?
2. Kapan sebaiknya sebuah logika diletakkan di `src/actions/` dibanding langsung di dalam handler?
