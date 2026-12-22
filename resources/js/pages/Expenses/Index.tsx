import { Link, router, useForm } from '@inertiajs/react';
import { type FormEvent, useState } from 'react';

import AppLayout from '../../layouts/AppLayout';
import type { Category, Expense } from '../../types/models';

interface Props {
    expenses: Expense[];
    categories: Category[];
    monthlyTotal: number;
}

function formatRupiah(amount: number): string {
    return new Intl.NumberFormat('id-ID', {
        style: 'currency',
        currency: 'IDR',
        maximumFractionDigits: 0,
    }).format(amount);
}

export default function ExpensesIndex({ expenses, categories, monthlyTotal }: Props) {
    const [editingId, setEditingId] = useState<number | null>(null);
    const { data, setData, post, patch, processing, errors, reset, transform } = useForm({
        category_id: categories[0] ? String(categories[0].id) : '',
        title: '',
        amount: '',
        spent_at: new Date().toISOString().slice(0, 10),
        notes: '',
    });

    function startEdit(expense: Expense) {
        setEditingId(expense.id);
        setData({
            category_id: String(expense.category_id),
            title: expense.title,
            amount: String(expense.amount),
            spent_at: expense.spent_at.slice(0, 10),
            notes: expense.notes ?? '',
        });
    }

    function cancelEdit() {
        setEditingId(null);
        reset();
    }

    function handleSubmit(e: FormEvent) {
        e.preventDefault();

        transform((form) => ({
            ...form,
            spent_at: form.spent_at ? `${form.spent_at}T00:00:00Z` : '',
        }));

        if (editingId !== null) {
            patch(`/expenses/${editingId}`, {
                onSuccess: () => cancelEdit(),
            });
        } else {
            post('/expenses', {
                onSuccess: () => reset(),
            });
        }
    }

    function handleDelete(id: number) {
        if (!confirm('Apakah Anda yakin ingin menghapus pengeluaran ini?')) return;

        router.delete(`/expenses/${id}`);
    }

    return (
        <AppLayout title="Expenses">
            <div className="space-y-8">
                {/* 1. Kartu Ringkasan Total Bulan Ini */}
                <section className="rounded-xl border border-zinc-200 bg-white p-6 flex items-center justify-between">
                    <p className="text-sm text-zinc-500">Total Pengeluaran Bulan Ini</p>
                    <p className="mt-1 text-3xl font-semibold text-zinc-900">{formatRupiah(monthlyTotal)}</p>

                    <button
                        type="button"
                        onClick={() => router.post('/expenses/exports')}
                        className="rounded-lg border border-zinc-300 bg-white px-4 py-2 text-sm font-medium text-zinc-700 hover:bg-zinc-100"
                    >
                        Export CSV
                    </button>
                </section>

                {/* 2. Form Tambah / Edit Pengeluaran */}
                <section className="rounded-xl border border-zinc-200 bg-white p-6">
                    <h2 className="text-lg font-semibold">
                        {editingId !== null ? 'Edit Pengeluaran' : 'Tambah Pengeluaran'}
                    </h2>

                    {categories.length === 0 ? (
                        <p className="mt-4 text-sm text-zinc-500">
                            Buat kategori terlebih dahulu di{' '}
                            <Link href="/categories" className="font-medium text-zinc-900 underline">
                                halaman Categories
                            </Link>
                            .
                        </p>
                    ) : (
                        <form onSubmit={handleSubmit} className="mt-4 grid grid-cols-1 gap-4 md:grid-cols-2">
                            {/* Lengkapi 5 input di sini:
                                1. <select> category_id (loop categories) + errors.category_id
                                2. <input type="text"> title + errors.title
                                3. <input type="number"> amount + errors.amount
                                4. <input type="date"> spent_at + errors.spent_at
                                5. <input type="text"> notes (opsional, md:col-span-2)
                                + Tombol Submit (dan tombol Batal jika editingId !== null) */}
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
                                    value={data.title}
                                    onChange={(e) => setData('title', e.target.value)}
                                    placeholder="Judul Pengeluaran"
                                    className="w-full rounded-lg border border-zinc-300 px-3 py-2 text-sm"
                                />
                                {errors.title && <p className="mt-1 text-xs text-red-600">{errors.title}</p>}
                            </div>

                            <div>
                                <input
                                    type="number"
                                    value={data.amount}
                                    onChange={(e) => setData('amount', e.target.value)}
                                    placeholder="Jumlah Pengeluaran"
                                    className="w-full rounded-lg border border-zinc-300 px-3 py-2 text-sm"
                                />
                                {errors.amount && <p className="mt-1 text-xs text-red-600">{errors.amount}</p>}
                            </div>

                            <div>
                                <input
                                    type="date"
                                    value={data.spent_at}
                                    onChange={(e) => setData('spent_at', e.target.value)}
                                    className="w-full rounded-lg border border-zinc-300 px-3 py-2 text-sm"
                                />
                                {errors.spent_at && <p className="mt-1 text-xs text-red-600">{errors.spent_at}</p>}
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
                                    {editingId !== null ? 'Simpan Perubahan' : 'Tambah Pengeluaran'}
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

                {/* 3. Daftar Pengeluaran */}
                <section className="rounded-xl border border-zinc-200 bg-white p-6">
                    <h2 className="text-lg font-semibold">Daftar Pengeluaran</h2>
                    {/* Lengkapi list expenses di sini:
                        - Jika kosong: "Belum ada pengeluaran."
                        - Jika ada: tampilkan expense.title, badge expense.category?.name,
                          tanggal expense.spent_at.slice(0, 10), formatRupiah(expense.amount),
                          tombol Edit (onClick={() => startEdit(expense)}),
                          dan tombol Hapus (onClick={() => handleDelete(expense.id)}). */}
                    {expenses.length === 0 ? (
                        <p className="mt-4 text-sm text-zinc-500">Belum ada pengeluaran.</p>
                    ) : (
                        <ul className="mt-4 space-y-4">
                            {expenses.map((expense) => (
                                <li
                                    key={expense.id}
                                    className="flex items-center justify-between rounded border border-zinc-200 p-4"
                                >
                                    <div>
                                        <p className="font-semibold">{expense.title}</p>
                                        <span className="inline-block rounded bg-gray-200 px-2 py-1 text-xs text-gray-700">
                                            {expense.category?.name}
                                        </span>
                                        <p className="text-sm text-zinc-500">{expense.spent_at.slice(0, 10)}</p>
                                    </div>
                                    <div className="flex items-center gap-2">
                                        <p className="font-semibold">{formatRupiah(expense.amount)}</p>
                                        <button
                                            onClick={() => startEdit(expense)}
                                            className="rounded bg-yellow-500 px-3 py-1 text-white hover:bg-yellow-600"
                                            type="button"
                                        >
                                            Edit
                                        </button>
                                        <button
                                            onClick={() => handleDelete(expense.id)}
                                            className="rounded bg-red-500 px-3 py-1 text-white hover:bg-red-600"
                                            type="button"
                                        >
                                            Hapus
                                        </button>
                                    </div>
                                </li>
                            ))}
                        </ul>
                    )}
                </section>
            </div>
        </AppLayout>
    );
}
