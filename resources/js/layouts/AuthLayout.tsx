import { Head, Link } from '@inertiajs/react';
import type { ReactNode } from 'react';

interface AuthLayoutProps {
    title: string;
    heading: string;
    subheading: string;
    footer: ReactNode;
    children: ReactNode;
}

export default function AuthLayout({ title, heading, subheading, footer, children }: AuthLayoutProps) {
    return (
        <>
            <Head title={title} />

            <div className="flex min-h-screen flex-col bg-white">
                <header className="px-8 py-6">
                    <Link href="/" className="text-sm font-semibold tracking-wider text-zinc-900 uppercase">
                        Expense <span className="font-light text-zinc-500">Tracker</span>
                    </Link>
                </header>

                <main className="flex flex-1 flex-col items-center justify-center px-4 pb-12">
                    <div className="w-full max-w-xs rounded-md border border-zinc-200 bg-white px-6 py-8 shadow-md">
                        <div className="text-center">
                            <h1 className="text-xl font-light tracking-tight text-zinc-900">{heading}</h1>
                            <p className="mt-1.5 text-xs text-zinc-500">{subheading}</p>
                        </div>

                        <div className="mt-6">{children}</div>
                    </div>

                    <div className="mt-6 text-center text-xs text-zinc-500">{footer}</div>
                </main>
            </div>
        </>
    );
}
