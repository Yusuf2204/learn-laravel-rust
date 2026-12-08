import { Head, Link } from '@inertiajs/react';
import type { ReactNode } from 'react';

interface AppLayoutProps {
    title: string;
    children: ReactNode;
}

export default function AppLayout({ title, children }: AppLayoutProps) {
    return (
        <>
            <Head title={title} />

            <div className="min-h-screen bg-zinc-50 text-zinc-900">
                <nav className="bg-zinc-900 text-zinc-50">
                    <div className="mx-auto max-w-5xl px-6 py-4">
                        <h1 className="text-lg font-semibold tracking-tight">Subscription & Expense Tracker</h1>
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
