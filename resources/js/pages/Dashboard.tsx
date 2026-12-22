import { Link } from '@inertiajs/react';

import AppLayout from '../layouts/AppLayout';
import type { Expense, Subscription } from '../types/models';

interface DashboardSummary {
    monthlyExpenses: number;
    activeSubscriptions: number;
    monthlySubscriptionEstimate: number;
    upcomingBills: number;
}

interface Props {
    laravelVersion: string;
    summary: DashboardSummary;
    recentExpenses: Expense[];
    upcomingSubscriptions: Subscription[];
}

function formatRupiah(amount: number): string {
    return new Intl.NumberFormat('id-ID', {
        style: 'currency',
        currency: 'IDR',
        maximumFractionDigits: 0,
    }).format(amount);
}

export default function Dashboard({ laravelVersion, summary, recentExpenses, upcomingSubscriptions }: Props) {
    return (
        <AppLayout title="Dashboard">
            <div className="space-y-8">
                <header className="flex flex-wrap items-center justify-between gap-4 border-b border-zinc-200 pb-6">
                    <div>
                        <h1 className="text-2xl font-semibold tracking-tight">Ringkasan Keuangan</h1>
                        <p className="mt-1 text-sm text-zinc-500">Laravel for Rust v{laravelVersion}</p>
                    </div>
                    <div className="flex items-center gap-2">
                        <Link
                            href="/expenses"
                            className="rounded-lg bg-zinc-900 px-4 py-2 text-sm font-medium text-white transition hover:bg-zinc-800"
                        >
                            + Pengeluaran
                        </Link>
                        <Link
                            href="/subscriptions"
                            className="rounded-lg border border-zinc-300 bg-white px-4 py-2 text-sm font-medium text-zinc-700 transition hover:bg-zinc-100"
                        >
                            + Langganan
                        </Link>
                    </div>
                </header>

                <section className="grid grid-cols-1 gap-4 md:grid-cols-3">
                    <SummaryCard label="Pengeluaran Bulan Ini" value={formatRupiah(summary.monthlyExpenses)} />
                    <SummaryCard
                        label="Langganan Aktif"
                        value={summary.activeSubscriptions}
                        subtext={`Estimasi ${formatRupiah(summary.monthlySubscriptionEstimate)} / bulan`}
                    />
                    <SummaryCard label="Tagihan 7 Hari ke Depan" value={summary.upcomingBills} />
                </section>

                <section className="grid grid-cols-1 gap-6 md:grid-cols-2">
                    <div className="rounded-xl border border-zinc-200 bg-white p-6">
                        <div className="flex items-center justify-between">
                            <h2 className="font-semibold text-zinc-900">Pengeluaran Terbaru</h2>
                            <Link href="/expenses" className="text-xs font-medium text-zinc-600 hover:text-zinc-900">
                                Lihat semua →
                            </Link>
                        </div>

                        {recentExpenses.length === 0 ? (
                            <p className="mt-4 text-sm text-zinc-500">Belum ada pengeluaran tercatat.</p>
                        ) : (
                            <ul className="mt-4 divide-y divide-zinc-100">
                                {recentExpenses.map((expense) => (
                                    <li key={expense.id} className="flex items-center justify-between py-3">
                                        <div className="min-w-0">
                                            <p className="truncate text-sm font-medium text-zinc-900">
                                                {expense.title}
                                            </p>
                                            <div className="mt-0.5 flex items-center gap-2 text-xs text-zinc-500">
                                                {expense.category && (
                                                    <span className="inline-flex items-center gap-1">
                                                        <span
                                                            className="h-2 w-2 rounded-full"
                                                            style={{
                                                                backgroundColor: expense.category.color ?? '#9ca3af',
                                                            }}
                                                        />
                                                        {expense.category.name}
                                                    </span>
                                                )}
                                                <span>·</span>
                                                <span>{expense.spent_at.slice(0, 10)}</span>
                                            </div>
                                        </div>
                                        <p className="ml-4 shrink-0 text-sm font-semibold text-zinc-900">
                                            {formatRupiah(expense.amount)}
                                        </p>
                                    </li>
                                ))}
                            </ul>
                        )}
                    </div>

                    <div className="rounded-xl border border-zinc-200 bg-white p-6">
                        <div className="flex items-center justify-between">
                            <h2 className="font-semibold text-zinc-900">Langganan Jatuh Tempo (7 Hari)</h2>
                            <Link
                                href="/subscriptions"
                                className="text-xs font-medium text-zinc-600 hover:text-zinc-900"
                            >
                                Lihat semua →
                            </Link>
                        </div>

                        {upcomingSubscriptions.length === 0 ? (
                            <p className="mt-4 text-sm text-zinc-500">
                                Tidak ada tagihan langganan dalam 7 hari ke depan.
                            </p>
                        ) : (
                            <ul className="mt-4 divide-y divide-zinc-100">
                                {upcomingSubscriptions.map((sub) => (
                                    <li key={sub.id} className="flex items-center justify-between py-3">
                                        <div className="min-w-0">
                                            <p className="truncate text-sm font-medium text-zinc-900">{sub.name}</p>
                                            <p className="mt-0.5 text-xs text-zinc-500">
                                                {sub.category?.name ?? 'Tanpa kategori'} · {sub.billing_cycle} ·{' '}
                                                {sub.next_billing_date}
                                            </p>
                                        </div>
                                        <p className="ml-4 shrink-0 text-sm font-semibold text-zinc-900">
                                            {formatRupiah(sub.amount)}
                                        </p>
                                    </li>
                                ))}
                            </ul>
                        )}
                    </div>
                </section>
            </div>
        </AppLayout>
    );
}

interface SummaryCardProps {
    label: string;
    value: string | number;
    subtext?: string;
}

function SummaryCard({ label, value, subtext }: SummaryCardProps) {
    return (
        <div className="rounded-xl border border-zinc-200 bg-white p-5 shadow-xs">
            <p className="text-sm text-zinc-500">{label}</p>
            <p className="mt-2 text-2xl font-semibold text-zinc-900">{value}</p>
            {subtext && <p className="mt-1 text-xs text-zinc-500">{subtext}</p>}
        </div>
    );
}
