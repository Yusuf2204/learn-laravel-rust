# Modul 03 — Validasi Input (`Valid<T>`) & Resource Handler CRUD

## Tujuan Pembelajaran
Setelah menyelesaikan modul ini, Anda diharapkan mampu:
1. Menyusun resource handler yang ramping menggunakan konvensi aksi standar (`index`, `store`, `update`, `destroy`).
2. Mendefinisikan struct validasi dengan `#[laravel::input(fills = ...)]` sebagai pengganti `FormRequest` di Laravel PHP.
3. Menggunakan route model binding, `create!`, `update!`, dan `redirect!` secara idiomatik.
4. Menulis feature test HTTP untuk jalur sukses maupun error validasi (`422`).

## Target Proyek
Membangun alur backend CRUD lengkap untuk **Kategori** dan **Pengeluaran**:
- `categories`: daftar kategori (`index`), tambah kategori (`store`), hapus kategori (`destroy`).
- `expenses`: daftar pengeluaran (`index`) beserta relasi kategori + ringkasan total pengeluaran bulan berjalan, tambah (`store`), ubah (`update`), dan hapus (`destroy`).

## Konsep Kunci (Laravel PHP → Laravel for Rust)
- `FormRequest` + `$fillable` → `#[laravel::input(fills = Expense)]` + `Valid(input): Valid<NewExpense>`.
- **Posisi argumen handler:** `Valid<T>` diletakkan di argumen terakhir karena ia mengonsumsi request body.
- **Authorization hook wajib:** Setiap struct `#[laravel::input]` yang dipakai di request harus mendeklarasikan aturan otorisasi (misal sementara `#[validate(anyone)]`, sebelum Auth ditambahkan di Modul 06).
- **Route model binding:** Parameter seperti `expense: Expense` di handler otomatis mencari record dan mengembalikan `404` jika tidak ditemukan.

## Langkah Kerja (Step-by-Step)
- [ ] **Langkah 1:** Rancang daftar endpoint untuk `categories` dan `expenses` di `src/routes/web.rs` (diskusikan dengan mentor jika perlu).
- [ ] **Langkah 2:** Buat `src/http/handlers/categories.rs` (`index`, `store`, `destroy`) dengan struct input tervalidasi.
- [ ] **Langkah 3:** Buat `src/http/handlers/expenses.rs` (`index`, `store`, `update`, `destroy`) dengan eager loading kategori (`.with(Expense::category)`).
- [ ] **Langkah 4:** Hitung ringkasan total pengeluaran bulan berjalan di `expenses::index` (gunakan `laravel::now()`, bukan `SystemTime::now()`).
- [ ] **Langkah 5:** Daftarkan handler baru di `src/http/handlers/mod.rs` dan route-nya di `src/routes/web.rs`.
- [ ] **Langkah 6:** Tulis feature test di `tests/categories.rs` dan `tests/expenses.rs` yang mencakup:
  - Menampilkan daftar data (`GET`)
  - Membuat data valid (`POST`) dan gagal validasi (`422`)
  - Mengubah (`PATCH`/`PUT`) dan menghapus (`DELETE`) data

## Referensi Dokumentasi Framework
Baca dari folder docs `laravel-rust`:
- `validation.md`
- `handlers.md` & `responses.md`
- `queries.md` & `time.md`
- `testing.md`

## Kriteria Selesai & Verifikasi
- [ ] Semua route muncul rapi di `laravel route:list`.
- [ ] Validasi menolak input kosong/tidak valid dengan error yang tepat.
- [ ] `cargo test` lulus untuk seluruh test `categories` dan `expenses`.
- [ ] `cargo clippy --all-targets` dan `cargo fmt --check` bersih.
- [ ] Commit progres ke Git.

## Refleksi Sebelum Lanjut
1. Bagaimana `#[laravel::input(fills = ...)]` mencegah *mass assignment vulnerability* pada waktu kompilasi?
2. Mengapa kita harus selalu menggunakan `laravel::now()` alih-alih `SystemTime::now()`?
