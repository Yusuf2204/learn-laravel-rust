import { Link, router, useForm } from '@inertiajs/react';
import { type FormEvent, useState } from 'react';

import AppLayout from '../../layouts/AppLayout';
import type { BillingCycle, Category, Paginator, Subscription, SubscriptionStatus } from '../../types/models';

interface Props {
    subscriptions: Paginator<Subscription>;
    categories: Category[];
    filters: {
        status: SubscriptionStatus | null;
        category_id: number | null;
    };
    monthlyEstimate: number;
    yearlyEstimate: number;
}

function formatRupiah(amount: number): string {
    return new Intl.NumberFormat('id-ID', {
        style: 'currency',
        currency: 'IDR',
        maximumFractionDigits: 0,
    }).format(amount);
}

export default function SubscriptionsIndex({
    subscriptions,
    categories,
    filters,
    monthlyEstimate,
    yearlyEstimate,
}: Props) {
    const [editingId, setEditingId] = useState<number | null>(null);
    const { data, setData, post, patch, processing, errors, reset } = useForm({
        category_id: categories[0] ? String(categories[0].id) : '',
        name: '',
        amount: '',
        billing_cycle: 'monthly' as BillingCycle,
        next_billing_date: new Date().toISOString().slice(0, 10),
        status: 'active' as SubscriptionStatus,
        notes: '',
    });

    function startEdit(sub: Subscription) {
        setEditingId(sub.id);
        setData({
            category_id: String(sub.category_id),
            name: sub.name,
            amount: String(sub.amount),
            billing_cycle: sub.billing_cycle,
            next_billing_date: sub.next_billing_date,
            status: sub.status,
            notes: sub.notes ?? '',
        });
    }

    function cancelEdit() {
        setEditingId(null);
        reset();
    }

    function handleSubmit(e: FormEvent) {
        e.preventDefault();

        if (editingId !== null) {
            patch(`/subscriptions/${editingId}`, { onSuccess: () => cancelEdit() });
        } else {
            post('/subscriptions', { onSuccess: () => reset() });
        }
    }

    function handleDelete(id: number) {
        if (!confirm('Hapus langganan ini?')) return;
        router.delete(`/subscriptions/${id}`);
    }

    function applyFilter(next: { status?: string; category_id?: string }) {
        router.get(
            '/subscriptions',
            {
                status: next.status ?? filters.status ?? '',
                category_id: next.category_id ?? (filters.category_id ? String(filters.category_id) : ''),
            },
            { preserveState: true, replace: true },
        );
    }

    return (
        <AppLayout title="Subscriptions">
            <div className="space-y-8">
                {/* 1. Ringkasan Estimasi Biaya */}
                <section className="grid grid-cols-1 gap-4 md:grid-cols-2">
                    <div className="rounded-xl border border-zinc-200 bg-white p-6">
                        <p className="text-sm text-zinc-500">Estimasi Biaya Bulanan (Aktif)</p>
                        <p className="mt-1 text-3xl font-semibold">{formatRupiah(monthlyEstimate)}</p>
                    </div>
                    <div className="rounded-xl border border-zinc-200 bg-white p-6">
                        <p className="text-sm text-zinc-500">Estimasi Biaya Tahunan (Aktif)</p>
                        <p className="mt-1 text-3xl font-semibold">{formatRupiah(yearlyEstimate)}</p>
                    </div>
                </section>

                {/* 2. Form Tambah / Edit Langganan */}
                <section className="rounded-xl border border-zinc-200 bg-white p-6">
                    <h2 className="text-lg font-semibold">
                        {editingId !== null ? 'Edit Langganan' : 'Tambah Langganan'}
                    </h2>

                    {categories.length === 0 ? (
                        <p className="mt-4 text-sm text-zinc-500">
                            Buat kategori dulu di{' '}
                            <Link href="/categories" className="underline">
                                Categories
                            </Link>
                            .
                        </p>
                    ) : (
                        <form onSubmit={handleSubmit} className="mt-4 grid grid-cols-1 gap-4 md:grid-cols-2">
                            {/* Lengkapi input:
                                - <select> category_id (loop categories)
                                - <input type="text"> name
                                - <input type="number"> amount
                                - <select> billing_cycle ('monthly' | 'yearly')
                                  onChange={(e) => setData('billing_cycle', e.target.value as BillingCycle)}
                                - <input type="date"> next_billing_date
                                - <select> status ('active' | 'paused' | 'cancelled')
                                  onChange={(e) => setData('status', e.target.value as SubscriptionStatus)}
                                - <input type="text"> notes (md:col-span-2)
                                - Tombol Submit + Batal (jika editingId !== null) */}
                            <div>
                                <select
                                    value={data.category_id}
                                    onChange={(e) => setData('category_id', e.target.value)}
                                    className="w-full rounded-lg border border-zinc-300 px-3 py-2 text-sm"
                                >
                                    <option value="">Pilih Kategori</option>
                                    {categories.map((category) => (
                                        <option key={category.id} value={category.id}>
                                            {category.name}
                                        </option>
                                    ))}
                                </select>
                                {errors.category_id && (
                                    <p className="mt-1 text-xs text-red-600">{errors.category_id}</p>
                                )}
                            </div>
                            <div>
                                <input
                                    type="text"
                                    value={data.name}
                                    onChange={(e) => setData('name', e.target.value)}
                                    placeholder="Nama Langganan"
                                    className="w-full rounded-lg border border-zinc-300 px-3 py-2 text-sm"
                                />
                                {errors.name && <p className="mt-1 text-xs text-red-600">{errors.name}</p>}
                            </div>
                            <div>
                                <input
                                    type="number"
                                    value={data.amount}
                                    onChange={(e) => setData('amount', e.target.value)}
                                    placeholder="Biaya Langganan"
                                    className="w-full rounded-lg border border-zinc-300 px-3 py-2 text-sm"
                                />
                                {errors.amount && <p className="mt-1 text-xs text-red-600">{errors.amount}</p>}
                            </div>
                            <div>
                                <select
                                    value={data.billing_cycle}
                                    onChange={(e) => setData('billing_cycle', e.target.value as BillingCycle)}
                                    className="w-full rounded-lg border border-zinc-300 px-3 py-2 text-sm"
                                >
                                    <option value="monthly">Bulanan (Monthly)</option>
                                    <option value="yearly">Tahunan (Yearly)</option>
                                </select>
                                {errors.billing_cycle && (
                                    <p className="mt-1 text-xs text-red-600">{errors.billing_cycle}</p>
                                )}
                            </div>
                            <div>
                                <input
                                    type="date"
                                    value={data.next_billing_date}
                                    onChange={(e) => setData('next_billing_date', e.target.value)}
                                    className="w-full rounded-lg border border-zinc-300 px-3 py-2 text-sm"
                                />
                                {errors.next_billing_date && (
                                    <p className="mt-1 text-xs text-red-600">{errors.next_billing_date}</p>
                                )}
                            </div>
                            <div>
                                <select
                                    value={data.status}
                                    onChange={(e) => setData('status', e.target.value as SubscriptionStatus)}
                                    className="w-full rounded-lg border border-zinc-300 px-3 py-2 text-sm"
                                >
                                    <option value="active">Active</option>
                                    <option value="paused">Paused</option>
                                    <option value="cancelled">Cancelled</option>
                                </select>
                                {errors.status && <p className="mt-1 text-xs text-red-600">{errors.status}</p>}
                            </div>
                            <div className="md:col-span-2">
                                <input
                                    type="text"
                                    value={data.notes}
                                    onChange={(e) => setData('notes', e.target.value)}
                                    placeholder="Catatan (opsional)"
                                    className="w-full rounded-lg border border-zinc-300 px-3 py-2 text-sm"
                                />
                                {errors.notes && <p className="mt-1 text-xs text-red-600">{errors.notes}</p>}
                            </div>
                            <div className="flex items-center gap-2 md:col-span-2">
                                <button
                                    type="submit"
                                    disabled={processing}
                                    className="rounded bg-blue-500 px-4 py-2 text-white hover:bg-blue-600 disabled:opacity-50"
                                >
                                    {editingId !== null ? 'Simpan Perubahan' : 'Tambah Langganan'}
                                </button>
                                {editingId !== null && (
                                    <button
                                        type="button"
                                        onClick={cancelEdit}
                                        className="rounded bg-gray-300 px-4 py-2 text-gray-700 hover:bg-gray-400"
                                    >
                                        Batal
                                    </button>
                                )}
                            </div>
                        </form>
                    )}
                </section>

                {/* 3. Filter & Daftar Langganan */}
                <section className="rounded-xl border border-zinc-200 bg-white p-6">
                    <div className="flex flex-wrap items-center justify-between gap-4">
                        <h2 className="text-lg font-semibold">Daftar Langganan ({subscriptions.total})</h2>

                        <div className="flex gap-3">
                            <select
                                value={filters.status ?? ''}
                                onChange={(e) => applyFilter({ status: e.target.value })}
                                className="rounded-lg border border-zinc-300 px-3 py-1.5 text-sm"
                            >
                                <option value="">Semua Status</option>
                                <option value="active">Active</option>
                                <option value="paused">Paused</option>
                                <option value="cancelled">Cancelled</option>
                            </select>

                            <select
                                value={filters.category_id ? String(filters.category_id) : ''}
                                onChange={(e) => applyFilter({ category_id: e.target.value })}
                                className="rounded-lg border border-zinc-300 px-3 py-1.5 text-sm"
                            >
                                <option value="">Semua Kategori</option>
                                {categories.map((cat) => (
                                    <option key={cat.id} value={cat.id}>
                                        {cat.name}
                                    </option>
                                ))}
                            </select>
                        </div>
                    </div>

                    {/* Loop `subscriptions.data` di sini (sama seperti `expenses.map(...)`):
                        tampilkan sub.name, sub.category?.name, sub.billing_cycle,
                        sub.next_billing_date, sub.status, formatRupiah(sub.amount),
                        tombol Edit (startEdit(sub)) & Hapus (handleDelete(sub.id)). */}

                    {subscriptions.data.length === 0 ? (
                        <p className="mt-4 text-sm text-zinc-500">Belum ada langganan.</p>
                    ) : (
                        <ul className="mt-4 space-y-4">
                            {subscriptions.data.map((sub) => (
                                <li
                                    key={sub.id}
                                    className="flex items-center justify-between rounded border border-zinc-200 p-4"
                                >
                                    <div className="space-y-1">
                                        <div className="flex items-center gap-2">
                                            <p className="font-semibold">{sub.name}</p>
                                            <span className="rounded bg-zinc-200 px-2 py-0.5 text-xs text-zinc-700">
                                                {sub.status}
                                            </span>
                                        </div>
                                        <p className="text-xs text-zinc-500">
                                            {sub.category?.name} · {sub.billing_cycle} · Tagihan:{' '}
                                            {sub.next_billing_date}
                                        </p>
                                    </div>

                                    <div className="flex items-center gap-2">
                                        <p className="font-semibold">{formatRupiah(sub.amount)}</p>
                                        <button
                                            type="button"
                                            onClick={() => startEdit(sub)}
                                            className="rounded bg-yellow-500 px-3 py-1 text-sm text-white hover:bg-yellow-600"
                                        >
                                            Edit
                                        </button>
                                        <button
                                            type="button"
                                            onClick={() => handleDelete(sub.id)}
                                            className="rounded bg-red-500 px-3 py-1 text-sm text-white hover:bg-red-600"
                                        >
                                            Hapus
                                        </button>
                                    </div>
                                </li>
                            ))}
                        </ul>
                    )}

                    {/* 4. Pagination */}
                    {subscriptions.last_page > 1 && (
                        <div className="mt-6 flex items-center justify-between border-t border-zinc-200 pt-4 text-sm">
                            <span>
                                Halaman {subscriptions.current_page} dari {subscriptions.last_page}
                            </span>
                            <div className="flex gap-2">
                                {subscriptions.prev_page_url && (
                                    <Link
                                        href={subscriptions.prev_page_url}
                                        className="rounded border border-zinc-300 px-3 py-1 hover:bg-zinc-100"
                                    >
                                        Sebelumnya
                                    </Link>
                                )}
                                {subscriptions.next_page_url && (
                                    <Link
                                        href={subscriptions.next_page_url}
                                        className="rounded border border-zinc-300 px-3 py-1 hover:bg-zinc-100"
                                    >
                                        Berikutnya
                                    </Link>
                                )}
                            </div>
                        </div>
                    )}
                </section>
            </div>
        </AppLayout>
    );
}
