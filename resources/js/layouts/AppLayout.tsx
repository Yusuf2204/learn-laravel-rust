import { Head, Link, router, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';
import type { User } from '../types/models';
interface AppLayoutProps {
    title: string;
    children: ReactNode;
}

export default function AppLayout({ title, children }: AppLayoutProps) {
    const { user } = usePage<{ user: User | null }>().props;

    return (
        <>
            <Head title={title} />

            <div className="min-h-screen bg-zinc-50 text-zinc-900">
                <nav className=" bg-zinc-900 text-zinc-50">
                    <div className="mx-auto max-w-5xl px-6 py-4">
                        <div className="flex items-center justify-between">
                            <h1 className="text-lg font-semibold tracking-tight">Subscription & Expense Tracker</h1>

                            {user ? (
                                <div className="flex items-center gap-4 text-sm">
                                    <span className="text-zinc-300">{user.name}</span>
                                    <button
                                        type="button"
                                        onClick={() => router.post('/logout')}
                                        className="rounded border border-zinc-600 px-3 py-1 hover:bg-zinc-800"
                                    >
                                        Logout
                                    </button>
                                </div>
                            ) : (
                                <div className="flex items-center gap-4 text-sm">
                                    <Link href="/login" className="hover:text-zinc-300">
                                        Login
                                    </Link>
                                    <Link
                                        href="/register"
                                        className="rounded bg-white px-3 py-1 font-medium text-zinc-900 hover:bg-zinc-200"
                                    >
                                        Register
                                    </Link>
                                </div>
                            )}
                        </div>

                        <ul className="mt-4 flex gap-6">
                            <li>
                                <Link href="/dashboard" className="hover:text-zinc-300">
                                    Dashboard
                                </Link>
                            </li>
                            <li>
                                <Link href="/expenses" className="hover:text-zinc-300">
                                    Expenses
                                </Link>
                            </li>
                            <li>
                                <Link href="/categories" className="hover:text-zinc-300">
                                    Categories
                                </Link>
                            </li>
                            <li>
                                <Link href="/subscriptions" className="hover:text-zinc-300">
                                    Subscriptions
                                </Link>
                            </li>
                        </ul>
                    </div>
                </nav>

                <main className="mx-auto max-w-5xl px-6 py-8">{children}</main>
            </div>
        </>
    );
}
