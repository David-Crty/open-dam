import { Link } from '@inertiajs/react';

import { Button } from '@/components/ui/button';
import type { PaginationLink } from '@/types';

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
