import type { LucideIcon } from 'lucide-react';
import type { ReactNode } from 'react';

import { cn } from '@/lib/utils';

/** What a list shows when it has nothing in it, and what to do about it. */
export default function EmptyState({
    icon: Icon,
    title,
    children,
    action,
    className,
}: {
    icon?: LucideIcon;
    title?: ReactNode;
    children?: ReactNode;
    action?: ReactNode;
    className?: string;
}) {
    return (
        <div
            className={cn(
                'flex flex-col items-center justify-center gap-3 rounded-xl border border-dashed p-12 text-center',
                className,
            )}
        >
            {Icon && (
                <div className="flex size-12 items-center justify-center rounded-lg border bg-card text-brand">
                    <Icon className="size-5" />
                </div>
            )}
            <div className="flex max-w-md flex-col gap-1">
                {title && <p className="font-medium">{title}</p>}
                {children && <p className="text-sm text-muted-foreground">{children}</p>}
            </div>
            {action}
        </div>
    );
}
