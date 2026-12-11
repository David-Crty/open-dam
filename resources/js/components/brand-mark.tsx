import { FolderOpen } from 'lucide-react';

import { cn } from '@/lib/utils';

/** The app's mark: the open folder on an orange tile. */
export default function BrandMark({ className }: { className?: string }) {
    return (
        <div
            className={cn(
                'flex size-8 shrink-0 items-center justify-center rounded-lg bg-primary text-primary-foreground',
                className,
            )}
        >
            <FolderOpen className="size-4" />
        </div>
    );
}
