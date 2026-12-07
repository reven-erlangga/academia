import { Link, usePage } from '@inertiajs/react';
import { GraduationCap } from 'lucide-react';
import type { ReactNode } from 'react';

import { Button } from '@/components/ui/button';

type SharedProps = {
    auth: { user?: { id: number; name: string; email: string; role: string } | null };
    name: string;
    status?: string | null;
};

export default function AppLayout({ children }: { children: ReactNode }) {
    const { auth, name, status } = usePage<SharedProps>().props;
    const user = auth?.user ?? null;

    return (
        <div className="min-h-screen bg-background text-foreground">
            <header className="sticky top-0 z-10 border-b border-border bg-background/95 backdrop-blur">
                <div className="mx-auto flex max-w-6xl items-center justify-between px-6 py-3">
                    <nav className="flex items-center gap-5">
                        <Link href="/" className="flex items-center gap-2 text-lg font-bold">
                            <GraduationCap className="size-5" />
                            {name || 'Academia'}
                        </Link>
                        <Link href="/courses" className="text-sm text-muted-foreground hover:text-foreground">
                            Katalog
                        </Link>
                        {user && (
                            <Link href="/dashboard" className="text-sm text-muted-foreground hover:text-foreground">
                                Dashboard
                            </Link>
                        )}
                        {user && (
                            <Link
                                href="/profile"
                                className="hidden text-sm text-muted-foreground hover:text-foreground sm:inline"
                            >
                                Profil
                            </Link>
                        )}
                    </nav>
                    <div className="flex items-center gap-2">
                        {user ? (
                            <>
                                <span className="hidden text-sm text-muted-foreground sm:inline">{user.name}</span>
                                <Button variant="ghost" size="sm" asChild>
                                    <Link href="/logout" method="post" as="button">
                                        Keluar
                                    </Link>
                                </Button>
                            </>
                        ) : (
                            <>
                                <Button variant="ghost" size="sm" asChild>
                                    <Link href="/login">Masuk</Link>
                                </Button>
                                <Button size="sm" asChild>
                                    <Link href="/register">Daftar</Link>
                                </Button>
                            </>
                        )}
                    </div>
                </div>
            </header>
            <main className="mx-auto max-w-6xl px-6 py-8">
                {typeof status === 'string' && status && (
                    <div className="mb-4 rounded-lg border border-emerald-200 bg-emerald-50 px-4 py-2.5 text-sm text-emerald-800">
                        {status}
                    </div>
                )}
                {children}
            </main>
        </div>
    );
}
