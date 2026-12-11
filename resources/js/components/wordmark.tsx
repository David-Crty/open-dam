import { cn } from '@/lib/utils';

/** The app's name, set in its gradient. */
export default function Wordmark({ name = 'Open DAM', className }: { name?: string; className?: string }) {
    return (
        <span
            className={cn(
                'bg-linear-to-r from-wordmark-from via-wordmark-via to-wordmark-to bg-clip-text font-bold tracking-wider text-transparent uppercase drop-shadow-[0_0_10px_var(--wordmark-glow)]',
                className,
            )}
        >
            {name}
        </span>
    );
}
