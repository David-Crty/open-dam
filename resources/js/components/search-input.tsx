import { Search } from 'lucide-react';
import type { ComponentProps } from 'react';

import { Input } from '@/components/ui/input';
import { cn } from '@/lib/utils';

/** A text field with a magnifier, for searching a list. */
export default function SearchInput({ className, ...props }: ComponentProps<typeof Input>) {
    return (
        <div className={cn('relative', className)}>
            <Search className="pointer-events-none absolute top-1/2 left-2.5 size-4 -translate-y-1/2 text-muted-foreground" />
            <Input type="search" className="pl-8" {...props} />
        </div>
    );
}
