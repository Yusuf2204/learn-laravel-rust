import { router, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import AppLayout from '../../layouts/AppLayout';
import type { Category } from '../../types/models';

interface Props {
    categories: Category[];
}

export default function CategoriesIndex({ categories }: Props) {
    const { data, setData, post, processing, reset, errors } = useForm({
        name: '',
        slug: '',
        color: '#3b82f6',
    });

    function handleSubmit(e: FormEvent) {
        e.preventDefault();

        post('/categories', {
            onSuccess: () => {
                reset();
            },
        });
    }

    function handleDelete(id: number) {
        if (!confirm('Apakah Anda yakin ingin menghapus kategori ini?')) return;
        router.delete(`/categories/${id}`);
    }

    return (
        <AppLayout title="Categories">
            <div className="space-y-8">
                {/* 1. Form Tambah Kategori */}
                <section className="rounded-xl border border-zinc-200 bg-white p-6">
                    <h2 className="text-lg font-semibold">Tambah Kategori</h2>

                    <form onSubmit={handleSubmit} className="mt-4 grid grid-cols-1 gap-4 md:grid-cols-3">
                        <div>
                            <label className="block text-sm font-medium text-zinc-700">Nama</label>
                            <input
                                type="text"
                                value={data.name}
                                onChange={(e) => setData('name', e.target.value)}
                                placeholder="Contoh: Makanan"
                                className="mt-1 w-full rounded-lg border border-zinc-300 px-3 py-2 text-sm"
                            />
                            {errors.name && <p className="mt-1 text-xs text-red-600">{errors.name}</p>}
                        </div>

                        <div>
                            <label className="block text-sm font-medium text-zinc-700">Slug</label>
                            <input
                                type="text"
                                value={data.slug}
                                onChange={(e) => setData('slug', e.target.value)}
                                placeholder="Contoh: slug-kategori"
                                className="mt-1 w-full rounded-lg border border-zinc-300 px-3 py-2 text-sm"
                            />
                            {errors.slug && <p className="mt-1 text-xs text-red-600">{errors.slug}</p>}
                        </div>

                        <div>
                            <label className="mt-1 h-10 w-full cursor-pointer rounded-lg border border-zinc-300 p-1">
                                Warna
                            </label>
                            <input
                                type="color"
                                value={data.color}
                                onChange={(e) => setData('color', e.target.value)}
                                className="mt-1 w-full rounded-lg border border-zinc-300 px-3 py-2 text-sm"
                            />
                            {errors.color && <p className="mt-1 text-xs text-red-600">{errors.color}</p>}
                        </div>

                        <div className="md:col-span-3">
                            <button
                                type="submit"
                                disabled={processing}
                                className="rounded-lg bg-zinc-900 px-4 py-2 text-sm font-medium text-white hover:bg-zinc-800 disabled:opacity-50"
                            >
                                {processing ? 'Menyimpan...' : 'Simpan Kategori'}
                            </button>
                        </div>
                    </form>
                </section>

                {/* 2. Daftar Kategori */}
                <section className="rounded-xl border border-zinc-200 bg-white p-6">
                    <h2 className="text-lg font-semibold">Daftar Kategori</h2>

                    {categories.length === 0 ? (
                        <p className="mt-4 text-sm text-zinc-500">Belum ada kategori.</p>
                    ) : (
                        <ul className="mt-4 divide-y divide-zinc-200">
                            {categories.map((category) => (
                                <li key={category.id} className="flex items-center justify-between py-3">
                                    <div className="flex items-center gap-3">
                                        <span
                                            className="h-3 w-3 rounded-full"
                                            style={{ backgroundColor: category.color ?? '#9ca3af' }}
                                        />
                                        <div>
                                            <p className="font-medium text-zinc-900">{category.name}</p>
                                            <p className="text-xs text-zinc-500">{category.slug}</p>
                                        </div>
                                    </div>

                                    <button
                                        type="button"
                                        onClick={() => handleDelete(category.id)}
                                        className="text-sm text-red-600 hover:underline"
                                    >
                                        Hapus
                                    </button>
                                </li>
                            ))}
                        </ul>
                    )}
                </section>
            </div>
        </AppLayout>
    );
}
