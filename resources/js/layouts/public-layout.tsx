import type { ReactNode } from 'react';

import BrandMark from '@/components/brand-mark';

export default function PublicLayout({ title, children }: { title: string; children: ReactNode }) {
    return (
        <div className="relative min-h-svh">
            <div aria-hidden className="grain absolute inset-x-0 top-0 -z-10 h-80" />
            <header className="border-b border-border/60">
                <div className="mx-auto flex h-14 max-w-6xl items-center gap-3 px-4">
                    <BrandMark className="size-7 rounded-md" />
                    <span className="truncate font-medium">{title}</span>
                </div>
            </header>
            <main className="mx-auto flex max-w-6xl flex-col gap-6 p-4 md:p-6">{children}</main>
        </div>
    );
}
