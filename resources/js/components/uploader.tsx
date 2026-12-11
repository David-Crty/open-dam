import { router } from '@inertiajs/react';
import { CheckCircle2, CircleAlert, Loader2, Upload, X } from 'lucide-react';
import { type DragEvent, type ReactNode, useCallback, useEffect, useRef, useState } from 'react';

import { Button } from '@/components/ui/button';
import { Progress } from '@/components/ui/progress';
import { isAssetDrag } from '@/components/library/asset-drag';
import { uploadFile } from '@/lib/http';
import { cn } from '@/lib/utils';

interface QueuedFile {
    id: number;
    file: File;
    progress: number;
    status: 'queued' | 'uploading' | 'done' | 'failed';
    error?: string;
}

const PARALLEL_UPLOADS = 3;
let nextId = 0;

/** Lets editors drop files anywhere inside `children`, uploading them a few at a time. */
export function UploadZone({
    folderId,
    maxUploadMb,
    enabled,
    children,
}: {
    folderId: number | null;
    maxUploadMb: number;
    enabled: boolean;
    children: (open: () => void) => ReactNode;
}) {
    const [queue, setQueue] = useState<QueuedFile[]>([]);
    const [dragging, setDragging] = useState(false);
    const input = useRef<HTMLInputElement>(null);
    const depth = useRef(0);

    const add = useCallback(
        (files: FileList | File[]) => {
            const limit = maxUploadMb * 1024 * 1024;
            const added = Array.from(files).map<QueuedFile>((file) => ({
                id: nextId++,
                file,
                progress: 0,
                status: file.size > limit ? 'failed' : 'queued',
                error: file.size > limit ? `Larger than ${maxUploadMb} MB` : undefined,
            }));
            setQueue((current) => [...current, ...added]);
        },
        [maxUploadMb],
    );

    useEffect(() => {
        const uploading = queue.filter((item) => item.status === 'uploading').length;
        const waiting = queue.filter((item) => item.status === 'queued').slice(0, PARALLEL_UPLOADS - uploading);

        waiting.forEach((item) => {
            setQueue((current) => current.map((q) => (q.id === item.id ? { ...q, status: 'uploading' } : q)));
            const fields: Record<string, string | Blob> = { file: item.file };
            if (folderId !== null) fields.folder_id = String(folderId);

            void uploadFile('/assets', fields, (progress) =>
                setQueue((current) => current.map((q) => (q.id === item.id ? { ...q, progress } : q))),
            ).then((result) =>
                setQueue((current) =>
                    current.map((q) =>
                        q.id === item.id
                            ? {
                                  ...q,
                                  progress: 1,
                                  status: result.ok ? 'done' : 'failed',
                                  error: result.error,
                              }
                            : q,
                    ),
                ),
            );
        });
    }, [queue, folderId]);

    const active = queue.some((item) => item.status === 'queued' || item.status === 'uploading');
    const finished = queue.filter((item) => item.status === 'done').length;

    useEffect(() => {
        if (!active && finished > 0) {
            router.reload({ only: ['assets', 'tree', 'people'] });
        }
    }, [active, finished]);

    if (!enabled) return <>{children(() => {})}</>;

    return (
        <div
            className="relative flex flex-1 flex-col gap-6"
            onDragEnter={(event) => {
                if (!carriesFiles(event)) return;
                depth.current++;
                setDragging(true);
            }}
            onDragLeave={(event) => {
                if (!carriesFiles(event)) return;
                depth.current--;
                if (depth.current <= 0) setDragging(false);
            }}
            onDragOver={(event) => {
                if (carriesFiles(event)) event.preventDefault();
            }}
            onDrop={(event) => {
                if (!carriesFiles(event)) return;
                event.preventDefault();
                depth.current = 0;
                setDragging(false);
                if (event.dataTransfer.files.length) add(event.dataTransfer.files);
            }}
        >
            <input
                ref={input}
                type="file"
                multiple
                className="hidden"
                onChange={(event) => {
                    if (event.target.files) add(event.target.files);
                    event.target.value = '';
                }}
            />
            {children(() => input.current?.click())}

            {dragging && (
                <div className="pointer-events-none absolute inset-0 z-20 flex items-center justify-center rounded-xl border-2 border-primary bg-brand-subtle/85 shadow-glow backdrop-blur-sm">
                    <div className="flex flex-col items-center gap-2 text-brand">
                        <Upload className="size-8 animate-pop" />
                        <p className="font-medium">Drop files to upload them here</p>
                    </div>
                </div>
            )}

            {queue.length > 0 && (
                <UploadQueue
                    queue={queue}
                    onClear={() => setQueue((current) => current.filter((item) => item.status === 'uploading'))}
                />
            )}
        </div>
    );
}

function carriesFiles(event: DragEvent) {
    return event.dataTransfer.types.includes('Files') && !isAssetDrag(event);
}

function UploadQueue({ queue, onClear }: { queue: QueuedFile[]; onClear: () => void }) {
    const done = queue.filter((item) => item.status === 'done').length;

    return (
        <div className="fixed right-4 bottom-4 z-30 w-80 rounded-xl bg-popover p-3 text-popover-foreground shadow-popover">
            <div className="mb-2 flex items-center justify-between">
                <p className="text-sm font-medium">
                    Uploaded {done} of {queue.length}
                </p>
                <Button variant="ghost" size="icon-xs" onClick={onClear} aria-label="Hide finished uploads">
                    <X />
                </Button>
            </div>
            <ul className="flex max-h-64 flex-col gap-2 overflow-y-auto">
                {queue.map((item) => (
                    <li key={item.id} className="flex flex-col gap-1">
                        <div className="flex items-center gap-2 text-xs">
                            {item.status === 'done' && <CheckCircle2 className="size-3.5 animate-pop text-success" />}
                            {item.status === 'failed' && <CircleAlert className="size-3.5 text-destructive" />}
                            {(item.status === 'uploading' || item.status === 'queued') && (
                                <Loader2 className="size-3.5 animate-spin text-muted-foreground" />
                            )}
                            <span className="min-w-0 flex-1 truncate">{item.file.name}</span>
                        </div>
                        {item.status === 'failed' ? (
                            <p className="text-xs text-destructive">{item.error}</p>
                        ) : (
                            <Progress
                                value={item.progress * 100}
                                className={cn('h-1', item.status === 'done' && 'opacity-50')}
                            />
                        )}
                    </li>
                ))}
            </ul>
        </div>
    );
}
