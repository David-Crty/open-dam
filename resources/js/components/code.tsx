import type { ComponentProps } from 'react';

import { cn } from '@/lib/utils';

/** Machine text inside a sentence or a row: a preset name, a path, a parameter. */
export function Code({ className, ...props }: ComponentProps<'code'>) {
    return <code className={cn('rounded-sm bg-muted px-1.5 py-0.5 text-xs', className)} {...props} />;
}

/** A block of machine text: a request body, a shell snippet. */
export function CodeBlock({ className, ...props }: ComponentProps<'pre'>) {
    return <pre className={cn('overflow-x-auto rounded-lg bg-muted p-3 text-xs', className)} {...props} />;
}
