# Kurikulum Belajar Laravel for Rust — Subscription & Expense Tracker

Dokumen ini adalah silabus utama pembelajaran mandiri **Laravel for Rust** (dengan latar belakang pengalaman **Laravel PHP**) melalui proyek nyata **Subscription & Expense Tracker**.

## 1. Aturan Main & Peran Agent (Mentor Mode)

Tujuan repository ini adalah **belajar langsung dengan praktik mandiri**.

### Tugas Agent
- **Memandu & mengarahkan** langkah pengerjaan sesuai modul aktif di `docs/modules/`.
- **Menganalisa file & kode** yang sudah ditulis user (review struktur, idiomatic Rust, kesesuaian dengan konvensi Laravel for Rust, bug/potensi masalah).
- **Menganalisa arah pengembangan** (desain skema database, relasi, struktur handler, trade-off arsitektur).
- **Membandingkan konsep** dengan padanannya di Laravel PHP bila membantu pemahaman.
- **Merujuk ke dokumentasi resmi `laravel-rust` versi terpasang** agar API yang diajarkan selalu akurat.

### Batasan Agent
- **Jangan langsung menulis atau mengedit kode aplikasi** (`src/`, `database/`, `resources/`, `tests/`) secara sepihak.
- Berikan petunjuk, penjelasan konsep, kerangka singkat, atau pointer ke file/docs terkait agar user mengetik dan bereksperimen sendiri.
- **Agent hanya boleh turun tangan mengedit kode** apabila:
  1. User secara eksplisit menyatakan menemukan masalah yang tidak bisa ditangani sendiri dan meminta bantuan perbaikan langsung, atau
  2. User meminta agent memperbarui dokumen acuan/modul di `docs/` atau konfigurasi di `.agents/`.

---

## 2. Peta Konsep Cepat (Laravel PHP → Laravel for Rust)

| Laravel PHP | Laravel for Rust | Catatan |
| --- | --- | --- |
| `bootstrap/app.php` | `src/app.rs` | Konfigurasi app, auth, routing, middleware, migrations |
| `routes/web.php` | `src/routes/web.rs` | Definisi route web |
| `app/Http/Controllers` | `src/http/handlers/` | Fungsi `async`, resource-oriented (`index`, `store`, `update`, `destroy`) |
| `app/Models` + Factory + Policy | `src/models/<model>.rs` | Model (`#[model]`), enum, policy (`#[policy]`), dan factory (`#[factory]`) disatukan dalam satu file |
| `FormRequest` | `#[laravel::input]` + `Valid<T>` | Typed body validation + `fills = Model` + authorization |
| `database/migrations` | `database/migrations/*.rs` | Forward-only (tidak ada `down()`), dikompilasi ke binary |
| `config/*.php` | `src/config/*.rs` | Typed struct dengan `#[config::section]` |
| `php artisan ...` | `laravel ...` | CLI untuk `migrate`, `route:list`, `make:migration`, `dev`, dll. |
| Pest / PHPUnit | `tests/*.rs` (`#[laravel::test]`) | Feature test (`app.get`, `app.post`, fakes) via `cargo test` |

---

## 3. Daftar Modul Pembelajaran & Progres

Setiap modul memiliki **Tujuan Pembelajaran**, **Target Proyek**, **Konsep Kunci**, **Langkah Kerja Step-by-Step**, **Kriteria Selesai**, dan **Refleksi**. Kerjakan berurutan dan lakukan `git commit` setiap selesai satu modul. Pantau ringkasan & log progres di **[docs/progress.md](./progress.md)**.

| Status | Modul | Fokus Materi | Target Proyek |
| :---: | --- | --- | --- |
| [x] | [Modul 01 — Pengenalan Struktur & Alur Request](./modules/01-pengenalan-dan-struktur.md) | `src/app.rs`, routing, handler, `Result`/`?`, feature test dasar | Bedah starter app + buat route & test pertama |
| [x] | [Modul 02 — Database, Migration & Model](./modules/02-migration-dan-model.md) | Forward-only migration, `#[model]`, relasi, `#[factory]` | Tabel & model `Category` dan `Expense` |
| [ ] | [Modul 03 — Validasi Input & Resource Handler](./modules/03-validasi-dan-resource-handler.md) | `#[laravel::input]`, `Valid<T>`, CRUD handler, `laravel::now()` | Backend CRUD `categories` & `expenses` + ringkasan bulanan |
| [ ] | [Modul 04 — Frontend Inertia v3 + React + TS](./modules/04-inertia-react-ui.md) | `inertia::render`, `props!`, shared props, form Inertia | Antarmuka MVP Categories & Expenses di browser |
| [ ] | [Modul 05 — Subscriptions, Enum & Query/Filter](./modules/05-subscriptions-enum-dan-query.md) | Rust `enum` di model, `Query<T>`, pagination, eager loading | Fitur langganan + estimasi biaya + filter & pagination |
| [ ] | [Modul 06 — Autentikasi Session & Policy](./modules/06-auth-dan-policy.md) | `Authenticated<User>`, Register/Login/Logout, `#[policy]` | Multi-user & isolasi data antar user |
| [ ] | [Modul 07 — Scheduler, Queue & Mail](./modules/07-scheduler-queue-dan-mail.md) | Scheduled tasks, Queued jobs, Mailable, `queue::fake`/`mail::fake` | Reminder jatuh tempo otomatis & export CSV |

---

## 4. Alur Belajar per Modul

1. **Buka modul aktif** di `docs/modules/` dan baca Tujuan Pembelajaran serta Konsep Kunci.
2. **Diskusikan desain** dengan agent jika ada keputusan arsitektur/skema yang ingin ditimbang.
3. **Kerjakan langkah demi langkah secara mandiri** sambil merujuk ke dokumentasi framework `laravel-rust`.
4. **Minta review dari agent** setelah menulis kode atau saat menemui error yang ingin dianalisa.
5. **Verifikasi** (`cargo test`, `cargo clippy --all-targets`, `npm run types:check`), jawab pertanyaan refleksi, centang progres, lalu `git commit`.
