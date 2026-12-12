import { Link } from '@inertiajs/react';

import { Button } from '@/components/ui/button';
import type { Paginated, PaginationLink } from '@/types';

export default function Pagination({ links }: { links: PaginationLink[] }) {
    if (links.length <= 3) return null;

    return (
        <nav className="flex flex-wrap items-center justify-center gap-1">
            {links.map((link, index) =>
                link.url ? (
                    <Button key={index} asChild size="sm" variant={link.active ? 'default' : 'ghost'}>
                        <Link href={link.url} preserveScroll dangerouslySetInnerHTML={{ __html: link.label }} />
                    </Button>
                ) : (
                    <span
                        key={index}
                        className="px-2 text-sm text-muted-foreground"
                        dangerouslySetInnerHTML={{ __html: link.label }}
                    />
                ),
            )}
        </nav>
    );
}

/** Which items a page shows out of how many, with the links to the other pages. */
export function PaginationFooter({ page }: { page: Paginated<unknown> }) {
    if (page.total === 0) return null;

    return (
        <div className="flex flex-wrap items-center justify-between gap-3">
            <p className="text-sm text-muted-foreground tabular-nums">
                {page.from !== null &&
                    `${page.from.toLocaleString()}–${page.to?.toLocaleString()} of ${page.total.toLocaleString()}`}
            </p>
            <Pagination links={page.links} />
        </div>
    );
}
