import { Loader2 } from 'lucide-react';

import { CopyField } from '@/components/copy-button';
import type { TransformationUrl } from '@/hooks/use-transformation-url';
import { cn } from '@/lib/utils';

interface TransformationPreviewProps {
    result: TransformationUrl | null;
    error: string | null;
    loading: boolean;
    /** Shows the untransformed image beside the result. */
    original?: string;
    /** Leaves out the transformation string and the URL, for small previews. */
    compact?: boolean;
}

/** The rendered result of a transformation, with the string and the URL that deliver it. */
export default function TransformationPreview({
    result,
    error,
    loading,
    original,
    compact = false,
}: TransformationPreviewProps) {
    const transformed = (
        <Pane label={original ? 'Transformed' : undefined} compact={compact}>
            {error ? (
                <p className="p-4 text-sm text-destructive">{error}</p>
            ) : result ? (
                <img src={result.url} alt="Transformation preview" className="max-h-full max-w-full object-contain" />
            ) : (
                loading && <Loader2 className="size-6 animate-spin text-muted-foreground" />
            )}
        </Pane>
    );

    return (
        <div className="flex min-w-0 flex-col gap-3">
            {original ? (
                <div className="grid gap-3 sm:grid-cols-2">
                    <Pane label="Original" compact={compact}>
                        <img src={original} alt="Original" className="max-h-full max-w-full object-contain" />
                    </Pane>
                    {transformed}
                </div>
            ) : (
                transformed
            )}
            {!compact && result && (
                <>
                    <code className="truncate text-xs text-muted-foreground">
                        {result.transformation || 'original'}
                    </code>
                    <CopyField value={result.url} />
                </>
            )}
        </div>
    );
}

function Pane({ label, compact, children }: { label?: string; compact: boolean; children: React.ReactNode }) {
    return (
        <figure className="flex min-w-0 flex-col gap-1.5">
            {label && <figcaption className="text-xs text-muted-foreground">{label}</figcaption>}
            <div
                className={cn(
                    'flex aspect-video items-center justify-center overflow-hidden border bg-[repeating-conic-gradient(var(--muted)_0_25%,transparent_0_50%)] bg-[length:20px_20px]',
                    compact ? 'rounded-lg' : 'rounded-xl',
                )}
            >
                {children}
            </div>
        </figure>
    );
}
