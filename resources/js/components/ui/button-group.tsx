import * as React from 'react';
import { cn } from 'cn';

/** Joins buttons side by side into one control, such as a split button. */
function ButtonGroup({ className, ...props }: React.ComponentProps<'div'>) {
    return (
        <div
            role="group"
            data-slot="button-group"
            className={cn(
                'flex w-fit items-stretch *:focus-visible:relative *:focus-visible:z-10 *:not-first:rounded-l-none *:not-last:rounded-r-none',
                className,
            )}
            {...props}
        />
    );
}

export { ButtonGroup };
