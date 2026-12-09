import { FolderOpen } from 'lucide-react';
import type { ReactNode } from 'react';

export default function PublicLayout({ title, children }: { title: string; children: ReactNode }) {
    return (
        <div className="min-h-svh bg-muted/40">
            <header className="border-b bg-background">
                <div className="mx-auto flex h-14 max-w-6xl items-center gap-3 px-4">
                    <div className="flex size-7 items-center justify-center rounded-md bg-primary text-primary-foreground">
                        <FolderOpen className="size-4" />
                    </div>
                    <span className="truncate font-medium">{title}</span>
                </div>
            </header>
            <main className="mx-auto flex max-w-6xl flex-col gap-6 p-4 md:p-6">{children}</main>
        </div>
    );
}
