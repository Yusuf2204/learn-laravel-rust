# Modul 07 — Background Work: Scheduler, Queued Job & Mail

## Tujuan Pembelajaran
Setelah menyelesaikan modul ini, Anda diharapkan mampu:
1. Membuat dan men-dispatch Queued Job untuk pekerjaan lambat/asynchronous.
2. Membuat Mailable untuk mengirim email notifikasi (dengan `MAIL_MAILER=log` di lokal).
3. Mendaftarkan Scheduled Task harian di `src/console/mod.rs` dengan callback tipis yang mudah diuji langsung.
4. Menguji job, mail, dan logika scheduler menggunakan `queue::fake()` dan `mail::fake()` serta `app.travel(...)` untuk mengontrol waktu.

## Target Proyek
Menambahkan otomasi latar belakang yang nyata pada **Subscription & Expense Tracker**:
- **Pengingat Tagihan Otomatis:** Scheduled task harian yang mencari langganan `Active` dengan `next_billing_date` dalam 3 hari ke depan, lalu men-dispatch job untuk mengirim email pengingat ke pemiliknya.
- **Export Pengeluaran ke CSV:** Endpoint untuk meminta export data pengeluaran user yang diproses di background oleh Queued Job dan disimpan ke `storage` lokal.

## Konsep Kunci (Laravel PHP → Laravel for Rust)
- `app/Jobs` → `src/jobs/`.
- `app/Mail` → `src/mail/`.
- `routes/console.php` / Kernel schedule → `src/console/mod.rs`.
- **Keep scheduler thin:** Callback scheduler cukup memanggil job atau fungsi async di `src/actions/`, sehingga logikanya bisa diuji langsung di test tanpa bergantung pada cron.
- **Time-travel testing:** Karena sejak awal kita selalu menggunakan `laravel::now()`, di test kita bisa memakai `app.travel(...)` untuk menyimulasikan tanggal jatuh tempo!

## Langkah Kerja (Step-by-Step)
- [ ] **Langkah 1:** Buat Mailable pengingat tagihan di `src/mail/` (berisi nama langganan, nominal, dan tanggal jatuh tempo).
- [ ] **Langkah 2:** Buat Queued Job `SendRenewalReminder` di `src/jobs/` yang menerima ID langganan, memuat data langganan + user, dan mengirim email.
- [ ] **Langkah 3:** Buat fungsi/action atau job pencari langganan yang akan jatuh tempo dalam 3 hari ke depan (hindari pengiriman duplikat pada hari yang sama jika perlu).
- [ ] **Langkah 4:** Daftarkan tugas harian tersebut pada scheduler di `src/console/mod.rs`.
- [ ] **Langkah 5:** Buat Queued Job `ExportExpensesCsv` di `src/jobs/` dan sub-resource handler `src/http/handlers/expense_exports.rs` (`store`) untuk memicu export dari tombol di UI.
- [ ] **Langkah 6:** Uji jalannya job secara nyata lewat worker di `laravel dev` (perhatikan log `[queue]` dan output `MAIL_MAILER=log`).
- [ ] **Langkah 7:** Tulis test langsung & feature test menggunakan `queue::fake()`, `mail::fake()`, dan `app.travel(...)`.

## Referensi Dokumentasi Framework
Baca dari folder docs `laravel-rust` & skill proyek:
- `queues.md`
- `mail.md`
- `scheduling.md`
- `testing.md`
- `.agents/skills/queues-and-workflows/SKILL.md`
- `.agents/skills/testing-laravel-rust-apps/SKILL.md`

## Kriteria Selesai & Verifikasi
- [ ] Job pengingat dan export CSV dapat diproses oleh `queue:work` tanpa error.
- [ ] Test memverifikasi job ter-dispatch (`queue::fake`) dan email terkirim (`mail::fake`) hanya untuk langganan yang benar-benar akan jatuh tempo dalam 3 hari.
- [ ] `cargo test`, `cargo clippy --all-targets`, dan `npm run types:check` lulus semua.
- [ ] Commit progres ke Git.

## Refleksi Akhir Proyek
1. Mengapa mengirim email dan membuat file export sebaiknya dipindahkan ke Queued Job daripada dijalankan langsung di HTTP handler?
2. Bagaimana `laravel::now()` dan `app.travel(...)` mempermudah pengujian fitur berbasis tanggal/jadwal?
