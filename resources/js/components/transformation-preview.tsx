import { ExternalLink, Loader2, TriangleAlert } from 'lucide-react';
import { type ReactNode, useState } from 'react';

import { Code } from '@/components/code';
import { CopyField } from '@/components/copy-button';
import { Button } from '@/components/ui/button';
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
                <p className="flex items-start gap-2 p-4 text-sm text-destructive">
                    <TriangleAlert className="mt-0.5 size-4 shrink-0" />
                    {error}
                </p>
            ) : result ? (
                <Image src={result.url} alt="Transformation preview" busy={loading} showSize={!compact} />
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
                        <Image src={original} alt="Original" showSize={!compact} />
                    </Pane>
                    {transformed}
                </div>
            ) : (
                transformed
            )}
            {!compact && result && (
                <div className="flex flex-col gap-2">
                    <Code className="truncate font-mono">{result.transformation || 'original'}</Code>
                    <div className="flex items-center gap-2">
                        <div className="min-w-0 flex-1">
                            <CopyField value={result.url} />
                        </div>
                        <Button variant="outline" size="icon-sm" asChild>
                            <a href={result.url} target="_blank" rel="noreferrer" aria-label="Open in a new tab">
                                <ExternalLink />
                            </a>
                        </Button>
                    </div>
                </div>
            )}
        </div>
    );
}

function Pane({ label, compact, children }: { label?: string; compact: boolean; children: ReactNode }) {
    return (
        <figure className="flex min-w-0 flex-col gap-1.5">
            {label && <figcaption className="text-xs text-muted-foreground">{label}</figcaption>}
            <div
                className={cn(
                    'relative flex aspect-video items-center justify-center overflow-hidden checkerboard border',
                    compact ? 'rounded-lg' : 'rounded-xl',
                )}
            >
                {children}
            </div>
        </figure>
    );
}

/**
 * An image filling its pane, labelled with its pixel size. A new source loads behind the current
 * image, which stays under a spinner until the new one replaces it.
 */
function Image({ src, alt, busy = false, showSize }: { src: string; alt: string; busy?: boolean; showSize: boolean }) {
    const [shown, setShown] = useState(src);
    const [loaded, setLoaded] = useState<{ src: string; size: string | null } | null>(null);
    const waiting = busy || shown !== src || loaded?.src !== shown;

    return (
        <>
            <img
                src={shown}
                alt={alt}
                className="max-h-full max-w-full object-contain"
                onLoad={({ currentTarget: image }) =>
                    setLoaded({ src: shown, size: `${image.naturalWidth} × ${image.naturalHeight}` })
                }
                onError={() => setLoaded({ src: shown, size: null })}
            />
            {shown !== src && (
                <img src={src} alt="" hidden onLoad={() => setShown(src)} onError={() => setShown(src)} />
            )}
            {showSize && loaded?.size && (
                <span className="absolute right-2 bottom-2 rounded-md bg-background/80 px-1.5 py-0.5 font-mono text-[11px] text-muted-foreground backdrop-blur">
                    {loaded.size}
                </span>
            )}
            {waiting && (
                <div className="absolute inset-0 flex items-center justify-center bg-background/40">
                    <Loader2 className="size-5 animate-spin text-foreground" />
                </div>
            )}
        </>
    );
}
