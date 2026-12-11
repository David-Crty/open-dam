import type { ReactNode } from 'react';

import { cn } from '@/lib/utils';

/** The page's title, with an optional line under it and its actions on the right. */
export default function PageHeader({
    title,
    badge,
    description,
    actions,
    className,
}: {
    title: ReactNode;
    badge?: ReactNode;
    description?: ReactNode;
    actions?: ReactNode;
    className?: string;
}) {
    return (
        <div className={cn('flex flex-wrap items-start gap-3', className)}>
            <div className="flex min-w-0 flex-1 basis-64 flex-col gap-1">
                <div className="flex min-w-0 items-center gap-2">
                    <h1 className="min-w-0 truncate text-title">{title}</h1>
                    {badge}
                </div>
                {description && <p className="text-sm text-muted-foreground">{description}</p>}
            </div>
            {actions && <div className="flex flex-wrap items-center gap-2">{actions}</div>}
        </div>
    );
}
