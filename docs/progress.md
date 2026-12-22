# Progress Belajar — Laravel for Rust (Subscription & Expense Tracker)

Dokumen ini memantau progres pengerjaan setiap modul, hasil verifikasi, dan catatan pelajaran penting selama belajar Laravel for Rust.

## Ringkasan Progres

- **Modul Selesai:** 7 / 7 (`100%`) 🎉
- **Status Proyek:** Selesai penuh — siap dipakai atau dikembangkan ke proyek latihan berikutnya!
- **Terakhir Diperbarui:** 2026-12-22

| Modul | Status | Tanggal Selesai | Ringkasan Output |
| --- | :---: | :---: | --- |
| [Modul 01 — Pengenalan Struktur & Alur Request](./modules/01-pengenalan-dan-struktur.md) | ✅ Selesai | 2026-12-03 | Route `GET /dashboard`, handler `dashboard::show` + `DashboardSummary` (`serde`), halaman React `Dashboard.tsx`, dan test `tests/dashboard.rs` |
| [Modul 02 — Database, Migration & Model](./modules/02-migration-dan-model.md) | ✅ Selesai | 2026-12-03 | Migration `categories` & `expenses`, model + relasi (`HasMany`/`BelongsTo`) + factory `Category` & `Expense`, dan test relasi `tests/model.rs` |
| [Modul 03 — Validasi Input & Resource Handler](./modules/03-validasi-dan-resource-handler.md) | ✅ Selesai | 2026-12-04 | Resource handler `categories` & `expenses` (`Valid<T>`, `create!`, `update!`, `delete`), ringkasan bulanan (`laravel::now()`), dan 9 feature test (`tests/categories.rs` & `tests/expenses.rs`) |
| [Modul 04 — Frontend Inertia v3 + React + TS](./modules/04-inertia-react-ui.md) | ✅ Selesai | 2026-12-07 | Tipe `models.ts`, `AppLayout.tsx`, halaman interaktif `Categories/Index.tsx` & `Expenses/Index.tsx` (CRUD + ringkasan bulanan), serta `Dashboard.tsx` terhubung ke layout |
| [Modul 05 — Subscriptions, Enum & Query/Filter](./modules/05-subscriptions-enum-dan-query.md) | ✅ Selesai | 2026-12-08 | Migration & model `Subscription` + 2 Rust enum (`BillingCycle`, `SubscriptionStatus`), handler `subscriptions` (`Query<T>`, `.paginate(10)`, estimasi biaya), 5 feature test, dan halaman `Subscriptions/Index.tsx` |
| [Modul 06 — Autentikasi Session & Policy](./modules/06-auth-dan-policy.md) | ✅ Selesai | 2026-12-21 | Register/Login/Logout (`sessions`, `registrations`), `AuthLayout` & UI Auth, migration `user_id`, `#[policy]` pada 3 model, proteksi route `Authenticate`, isolasi data multi-user, dan 25 feature test hijau |
| [Modul 07 — Scheduler, Queue & Mail](./modules/07-scheduler-queue-dan-mail.md) | ✅ Selesai | 2026-12-22 | Mailable `RenewalReminder` + template, job `SendRenewalReminder` & `ExportExpensesCsv`, scheduler harian di `src/console/mod.rs`, sub-resource `expense_exports`, tombol Export CSV, dan 29/29 test hijau |

---

## Log & Catatan per Modul

### Modul 01 — Pengenalan Struktur & Alur Request (✅ 2026-12-03)
- **File yang dibuat/diubah:**
  - `src/http/handlers/dashboard.rs`
  - `src/http/handlers/mod.rs`
  - `src/routes/web.rs`
  - `resources/js/pages/Dashboard.tsx`
  - `tests/dashboard.rs`
- **Verifikasi:**
  - `npm run types:check` — Lulus
  - `npm run check` — Lulus (13 file rapi, 0 warning/error)
  - `cargo fmt --check` — Lulus
  - `cargo clippy --all-targets` — Lulus
  - `cargo test` — Lulus (3/3 test hijau)
- **Pelajaran Penting:**
  - Module internal di `src/` didaftarkan lewat `pub mod ...` (bukan ditambahkan ke `Cargo.toml`).
  - Data terstruktur dari Rust ke Inertia React memakai `#[derive(Serialize)]` + `#[serde(rename_all = "camelCase")]` agar cocok dengan `interface Props` di TypeScript.
  - `inertia::render("Dashboard", ...)` memetakan langsung ke `resources/js/pages/Dashboard.tsx`.

### Modul 02 — Database, Migration & Model (✅ 2026-12-03)
- **File yang dibuat/diubah:**
  - `database/migrations/2026_12_03_062417_create_categories_table.rs`
  - `database/migrations/2026_12_03_062433_create_expenses_table.rs`
  - `src/models/category.rs`
  - `src/models/expense.rs`
  - `src/models/mod.rs`
  - `tests/model.rs`
- **Verifikasi:**
  - `laravel migrate:fresh` — Lulus
  - `cargo fmt --check` — Lulus
  - `cargo clippy --all-targets` — Lulus (0 warning)
  - `cargo test` — Lulus (4/4 test hijau, termasuk `category_and_expense_relationships_work`)
- **Pelajaran Penting:**
  - Migration bersifat *forward-only* (tanpa `down()`); selama lokal sebelum rilis bisa ubah migration & jalankan `laravel migrate:fresh`.
  - Di `laravel-rust`, relasi (`#[has_many]`, `#[belongs_to]`) adalah **field di dalam `struct` model**, dan model + factory disatukan dalam satu file.
  - Relasi tidak pernah lazy-load: harus dimuat eksplisit dengan `.with(...)`, lalu setelah di-load langsung bisa diakses (`loaded_expense.category.name`, `loaded_category.expenses.len()`).
  - Pada `#[laravel::test]`, parameter `_app: Application` diperlukan agar aplikasi & `.refresh_database()` aktif saat menguji database.

### Modul 03 — Validasi Input & Resource Handler (✅ 2026-12-04)
- **File yang dibuat/diubah:**
  - `src/http/handlers/categories.rs`
  - `src/http/handlers/expenses.rs`
  - `src/http/handlers/mod.rs`
  - `src/routes/web.rs`
  - `tests/categories.rs`
  - `tests/expenses.rs`
- **Verifikasi:**
  - `cargo fmt` — Lulus
  - `cargo clippy --all-targets` — Lulus (0 warning)
  - `cargo test` — Lulus (13/13 test hijau: `api`, `categories`, `dashboard`, `expenses`, `model`, `welcome`)
- **Pelajaran Penting:**
  - `#[laravel::input(fills = Model)]` menggabungkan validasi `FormRequest` + `$fillable` secara compile-time, dan wajib mendeklarasikan otorisasi (`#[validate(anyone)]` / `#[validate(authenticated)]`).
  - `Valid<T>` selalu berada di argumen terakhir handler karena mengonsumsi request body.
  - Operasi `async` di Rust tidak berjalan sebelum `.await` dipanggil (baik `app.post(...).await` maupun `app.assert_database_has(...).await`).
  - `laravel::now()` digunakan untuk kalkulasi tanggal (seperti awal bulan berjalan) agar tetap deterministik saat time-travel di test.

### Modul 04 — Frontend Inertia v3 + React + TypeScript (✅ 2026-12-07)
- **File yang dibuat/diubah:**
  - `resources/js/types/models.ts`
  - `resources/js/layouts/AppLayout.tsx`
  - `resources/js/pages/Categories/Index.tsx`
  - `resources/js/pages/Expenses/Index.tsx`
  - `resources/js/pages/Dashboard.tsx`
- **Verifikasi:**
  - `npm run types:check` — Lulus (0 error)
  - `npm run check` — Lulus
  - Uji manual di browser (`http://localhost:8100/categories` & `/expenses`) — CRUD Tambah, Edit, Hapus & ringkasan bulanan berjalan mulus
- **Pelajaran Penting:**
  - Field `#[model]` Rust diserialisasi sebagai `snake_case` secara default, jadi interface TypeScript harus mencocokkan nama field yang dikirim backend.
  - Controlled input di React (`value={data.xxx}` + `onChange`) wajib terpasang agar state `useForm` sinkron saat tambah maupun edit data.
  - `transform(...)` pada `useForm` berguna untuk mengubah format `<input type="date">` (`YYYY-MM-DD`) menjadi ISO-8601 UTC (`YYYY-MM-DDT00:00:00Z`) sebelum dikirim ke field `Timestamp` di Rust.

### Modul 05 — Subscriptions, Rust Enum & Typed Query/Filter (✅ 2026-12-08)
- **File yang dibuat/diubah:**
  - `database/migrations/2026_12_07_073359_create_subscriptions_table.rs`
  - `src/models/subscription.rs`
  - `src/models/mod.rs`
  - `src/http/handlers/subscriptions.rs`
  - `src/http/handlers/mod.rs`
  - `src/routes/web.rs`
  - `tests/subscription.rs`
  - `resources/js/types/models.ts`
  - `resources/js/layouts/AppLayout.tsx`
  - `resources/js/pages/Subscriptions/Index.tsx`
- **Verifikasi:**
  - `laravel migrate` — Lulus (6 migrations)
  - `cargo fmt` & `cargo clippy --all-targets` — Lulus (0 warning)
  - `cargo test` — Lulus (18/18 test hijau)
  - `npm run types:check` & `npm run check` — Lulus (18 file rapi, 0 error/warning)
- **Pelajaran Penting:**
  - Rust `enum` dengan `#[derive(Enum)]` + `#[serde(rename_all = "snake_case")]` bisa langsung menjadi kolom database & query filter yang 100% type-safe.
  - `#[laravel::query]` + `Query<T>` membuat filter URL bersifat *lenient* (nilai query string tidak valid otomatis fallback ke `None`).
  - `Paginator<T>` di Rust otomatis ter-serialisasi dengan field `data`, `current_page`, `last_page`, `prev_page_url`, `next_page_url`, dan `total`.
  - Di React/JSX, penamaan komponen *case-sensitive* (`<Link>` dari Inertia ≠ `<link>` HTML void tag).

### Modul 06 — Autentikasi Session & Otorisasi (`#[policy]`) (✅ 2026-12-21)
- **File yang dibuat/diubah:**
  - `database/migrations/2026_12_21_090747_add_user_id_to_tracker_tables.rs`
  - `src/http/handlers/sessions.rs`, `src/http/handlers/registrations.rs`
  - `src/http/handlers/dashboard.rs`, `categories.rs`, `expenses.rs`, `subscriptions.rs`, `mod.rs`
  - `src/http/middleware/handle_inertia_requests.rs`
  - `src/models/category.rs`, `expense.rs`, `subscription.rs`, `mod.rs`
  - `src/routes/web.rs`
  - `resources/js/layouts/AuthLayout.tsx`, `AppLayout.tsx`, `resources/js/types/models.ts`
  - `resources/js/pages/Auth/Login.tsx`, `Register.tsx`
  - `tests/auth.rs`, `dashboard.rs`, `categories.rs`, `expenses.rs`, `subscription.rs`, `welcome.rs`
- **Verifikasi:**
  - `laravel migrate:fresh` — Lulus (7 migrations)
  - `cargo fmt` & `cargo clippy --all-targets` — Lulus (0 warning)
  - `cargo test` — Lulus (25/25 test hijau, termasuk auth & isolasi lintas user `403`)
- **Pelajaran Penting:**
  - Satu handler tidak boleh dipasang di dua route sekaligus jika dipakai oleh `redirect!(handler)` — gunakan `route.redirect("/", "/dashboard")` untuk alias root.
  - `Authenticated(user): Authenticated<User>` mengekstrak user login secara otomatis, dan `user.authorize(Policy::ability, &record).await?` mengecek izin pada level compile-time.
  - Di test Laravel for Rust, `.acting_as(&user)` dipanggil pada `TestRequest` (`app.get("/...").acting_as(&user).await`), bukan pada `Application`.

### Modul 07 — Background Work: Scheduler, Queued Job & Mail (✅ 2026-12-22)
- **File yang dibuat/diubah:**
  - `resources/views/mail/renewal-reminder.html`
  - `src/mail.rs`
  - `src/jobs/send_renewal_reminder.rs`, `src/jobs/export_expenses_csv.rs`, `src/jobs/mod.rs`
  - `src/console/mod.rs`, `src/lib.rs`
  - `src/http/handlers/expense_exports.rs`, `src/http/handlers/mod.rs`, `src/routes/web.rs`
  - `resources/js/pages/Expenses/Index.tsx`
  - `tests/reminders.rs`, `tests/expense_exports.rs`
- **Verifikasi:**
  - `cargo fmt --check` & `cargo clippy --all-targets` — Lulus (0 warning)
  - `cargo test` — Lulus (29/29 test hijau)
  - `npm run types:check` & `npm run check` — Lulus (22 file rapi, 0 error/warning)
- **Pelajaran Penting:**
  - `#[job]`, `#[schedule::tasks]`, dan `#[derive(Mailable)]` hanya ter-discover otomatis pada module yang didaftarkan di `src/lib.rs`.
  - Aksi non-CRUD seperti export dibentuk sebagai sub-resource handler (`expense_exports::store`).
  - Closure `.state(move |s, _| ...)` memerlukan `move` agar variabel dari scope luar (`today`) ikut terbawa dengan aman.
  - `queue::fake()`, `mail::fake()`, dan `storage::fake("local")?` memungkinkan pengujian background work dan file storage secara cepat dan terisolasi.
