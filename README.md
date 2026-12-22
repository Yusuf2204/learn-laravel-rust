# Learn Laravel for Rust — Subscription & Expense Tracker

Repository catatan belajar pribadi untuk mempelajari **Laravel for Rust** melalui pembangunan proyek nyata **Subscription & Expense Tracker** dari nol hingga selesai.

## Tujuan Pembelajaran

- Memetakan konsep dan kebiasaan kerja dari **Laravel PHP** ke pola idiomatik **Laravel for Rust**.
- Membiasakan diri dengan konsep inti Rust di dalam aplikasi web full-stack (`Result`/`?`, `async`/`await`, typed queries, `serde`, ownership, dan macro).
- Membangun aplikasi full-stack yang teruji (feature test & direct job test) menggunakan pendekatan kurikulum bertahap per modul.

## Fitur Proyek

- **Dashboard Ringkasan** — Menampilkan total pengeluaran bulan berjalan, jumlah & estimasi biaya bulanan langganan aktif, 5 pengeluaran terbaru, serta tagihan langganan yang jatuh tempo dalam 7 hari ke depan.
- **Categories** — Manajemen kategori pengeluaran dengan slug unik dan pilihan warna.
- **Expenses** — Pencatatan pengeluaran (CRUD), ringkasan total bulan berjalan, dan **Export CSV** di background lewat Queued Job.
- **Subscriptions** — Manajemen langganan bulanan/tahunan menggunakan Rust `enum` (`BillingCycle`, `SubscriptionStatus`), kalkulasi estimasi biaya bulanan/tahunan, filter query string yang *lenient* (`Query<T>`), dan pagination.
- **Autentikasi & Otorisasi Multi-User** — Register, Login, Logout berbasis session guard, proteksi route (`Authenticate`), dan isolasi data antar user menggunakan `#[policy]`.
- **Otomasi Background** — Scheduled task harian untuk mencari langganan yang jatuh tempo dalam 3 hari ke depan dan mengirim email pengingat (`Mailable`) melalui Queued Job.

## Stack Utama

- **Backend:** Laravel for Rust (`laravel-rust`), PostgreSQL
- **Frontend:** Inertia v3, React, TypeScript, Tailwind CSS v4
- **Testing:** `#[laravel::test]` (29 test meliputi HTTP feature test, isolasi policy, `queue::fake`, `mail::fake`, dan `storage::fake`)

## Dokumentasi & Catatan Belajar

- [Silabus & Aturan Belajar](./docs/learning-guide.md)
- [Log Progres Modul (7 / 7 Selesai)](./docs/progress.md)
- Modul Pembelajaran:
  1. [Modul 01 — Pengenalan Struktur & Alur Request](./docs/modules/01-pengenalan-dan-struktur.md)
  2. [Modul 02 — Database, Forward-Only Migration & Model](./docs/modules/02-migration-dan-model.md)
  3. [Modul 03 — Validasi Input & Resource Handler CRUD](./docs/modules/03-validasi-dan-resource-handler.md)
  4. [Modul 04 — Frontend Inertia v3 + React + TypeScript](./docs/modules/04-inertia-react-ui.md)
  5. [Modul 05 — Subscriptions, Rust Enum & Typed Query/Filter](./docs/modules/05-subscriptions-enum-dan-query.md)
  6. [Modul 06 — Autentikasi Session & Otorisasi (`#[policy]`)](./docs/modules/06-auth-dan-policy.md)
  7. [Modul 07 — Background Work: Scheduler, Queued Job & Mail](./docs/modules/07-scheduler-queue-dan-mail.md)
