import { Head, Link } from '@inertiajs/react';

interface DashboardSummary {
    monthlyExpenses: number;
    activeSubscriptions: number;
    upcomingBills: number;
}

interface Props {
    laravelVersion: string;
    summary: DashboardSummary;
}

function formatRupiah(amount: number): string {
    return new Intl.NumberFormat('id-ID', {
        style: 'currency',
        currency: 'IDR',
        maximumFractionDigits: 0,
    }).format(amount);
}

export default function Dashboard({ laravelVersion, summary }: Props) {
    return (
        <>
            <Head title="Dashboard" />

            <div className="min-h-screen bg-zinc-50 text-zinc-900">
                <div className="mx-auto max-w-5xl space-y-8 px-6 py-10">
                    {/* Bagian A: Header */}
                    <header className="flex items-center justify-between border-b border-zinc-200 pb-6">
                        <div>
                            <h1 className="text-2xl font-semibold tracking-tight">Subscription & Expense Tracker</h1>
                            <p className="mt-1 text-sm text-zinc-500">Laravel for Rust v{laravelVersion}</p>
                        </div>
                        <Link
                            href="/"
                            className="rounded-lg border border-zinc-300 bg-white px-4 py-2 text-sm font-medium text-zinc-700 transition hover:bg-zinc-100"
                        >
                            Kembali
                        </Link>
                    </header>

                    {/* Bagian B: 3 Summary Cards */}
                    <section className="grid grid-cols-1 gap-4 md:grid-cols-3">
                        <SummaryCard label="Pengeluaran Bulan Ini" value={formatRupiah(summary.monthlyExpenses)} />
                        <SummaryCard label="Langganan Aktif" value={summary.activeSubscriptions.toString()} />
                        <SummaryCard label="Tagihan Mendatang" value={summary.upcomingBills.toString()} />
                    </section>

                    {/* Bagian C: 2 Placeholder Section */}
                    <section className="grid grid-cols-1 gap-6 md:grid-cols-2">
                        <div className="rounded-xl border border-zinc-200 bg-white p-6">
                            <h2 className="font-medium text-zinc-900">Pengeluaran Terbaru</h2>
                            <p className="mt-2 text-sm text-zinc-500">
                                Belum ada data — akan terhubung ke database di Modul 02.
                            </p>
                        </div>

                        <div className="rounded-xl border border-zinc-200 bg-white p-6">
                            <h2 className="font-medium text-zinc-900">Langganan Akan Jatuh Tempo</h2>
                            <p className="mt-2 text-sm text-zinc-500">
                                Belum ada data — akan terhubung ke database di Modul 02.
                            </p>
                        </div>
                    </section>
                </div>
            </div>
        </>
    );
}

interface SummaryCardProps {
    label: string;
    value: string | number;
}

function SummaryCard({ label, value }: SummaryCardProps) {
    return (
        <div className="rounded-xl border border-zinc-200 bg-white p-5 shadow-xs">
            <p className="text-sm text-zinc-500">{label}</p>
            <p className="mt-2 text-2xl font-semibold text-zinc-900">{value}</p>
        </div>
    );
}
