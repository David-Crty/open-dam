import { router } from '@inertiajs/react';
import { CheckCircle2, CircleAlert, Loader2, Upload, X } from 'lucide-react';
import { type DragEvent, type ReactNode, useCallback, useEffect, useRef, useState } from 'react';
import { toast } from 'sonner';

import { Button } from '@/components/ui/button';
import { Progress } from '@/components/ui/progress';
import { isAssetDrag } from '@/components/library/asset-drag';
import { postJson, uploadFile } from '@/lib/http';
import { cn } from '@/lib/utils';

interface QueuedFile {
    id: number;
    file: File;
    folderId: number | null;
    progress: number;
    status: 'queued' | 'uploading' | 'done' | 'failed';
    error?: string;
}

const PARALLEL_UPLOADS = 3;
let nextId = 0;

export interface UploadPickers {
    chooseFiles: () => void;
    chooseFolder: () => void;
}

/**
 * Lets editors drop files anywhere inside `children`, or choose them, uploading them a few at a
 * time. A dropped or chosen directory becomes a folder of the same name, with its subdirectories.
 */
export function UploadZone({
    folderId,
    maxUploadMb,
    enabled,
    children,
}: {
    folderId: number | null;
    maxUploadMb: number;
    enabled: boolean;
    children: (pickers: UploadPickers) => ReactNode;
}) {
    const [queue, setQueue] = useState<QueuedFile[]>([]);
    const [dragging, setDragging] = useState(false);
    const input = useRef<HTMLInputElement>(null);
    const folderInput = useRef<HTMLInputElement | null>(null);
    const depth = useRef(0);

    const add = useCallback(
        (files: { file: File; folderId: number | null }[]) => {
            const limit = maxUploadMb * 1024 * 1024;
            const added = files.map<QueuedFile>(({ file, folderId }) => ({
                id: nextId++,
                file,
                folderId,
                progress: 0,
                status: file.size > limit ? 'failed' : 'queued',
                error: file.size > limit ? `Larger than ${maxUploadMb} MB` : undefined,
            }));
            setQueue((current) => [...current, ...added]);
        },
        [maxUploadMb],
    );

    const addTree = useCallback(
        async (read: () => Tree | Promise<Tree>) => {
            try {
                const { files, directories } = await read();
                if (directories.length === 0) return;
                const ids = await postJson<Record<string, number>>('/folder-paths', {
                    parent_id: folderId,
                    paths: directories,
                });
                router.flushAll();
                router.reload({ only: ['folders', 'tree'] });
                add(files.map(({ file, directory }) => ({ file, folderId: ids[directory] ?? folderId })));
            } catch (error) {
                toast.error(error instanceof Error ? error.message : 'The folder could not be read.');
            }
        },
        [add, folderId],
    );

    useEffect(() => {
        const uploading = queue.filter((item) => item.status === 'uploading').length;
        const waiting = queue.filter((item) => item.status === 'queued').slice(0, PARALLEL_UPLOADS - uploading);

        waiting.forEach((item) => {
            setQueue((current) => current.map((q) => (q.id === item.id ? { ...q, status: 'uploading' } : q)));
            const fields: Record<string, string | Blob> = { file: item.file };
            if (item.folderId !== null) fields.folder_id = String(item.folderId);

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
    }, [queue]);

    const active = queue.some((item) => item.status === 'queued' || item.status === 'uploading');
    const finished = queue.filter((item) => item.status === 'done').length;

    useEffect(() => {
        if (!active && finished > 0) {
            router.reload({ only: ['assets', 'folders', 'tree', 'people'] });
        }
    }, [active, finished]);

    if (!enabled) return <>{children({ chooseFiles: () => {}, chooseFolder: () => {} })}</>;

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
                const entries = Array.from(event.dataTransfer.items, (item) => item.webkitGetAsEntry());
                if (entries.some((entry) => entry?.isDirectory)) {
                    void addTree(() => readTree(entries.filter((entry) => entry !== null)));
                } else {
                    add(Array.from(event.dataTransfer.files, (file) => ({ file, folderId })));
                }
            }}
        >
            <input
                ref={input}
                type="file"
                multiple
                className="hidden"
                onChange={(event) => {
                    if (event.target.files) add(Array.from(event.target.files, (file) => ({ file, folderId })));
                    event.target.value = '';
                }}
            />
            <input
                ref={(element) => {
                    folderInput.current = element;
                    if (element) element.webkitdirectory = true;
                }}
                type="file"
                multiple
                className="hidden"
                onChange={(event) => {
                    const files = event.target.files;
                    if (files) void addTree(() => treeOf(files));
                    event.target.value = '';
                }}
            />
            {children({
                chooseFiles: () => input.current?.click(),
                chooseFolder: () => folderInput.current?.click(),
            })}

            {dragging && (
                <div className="pointer-events-none absolute inset-0 z-20 flex items-center justify-center rounded-xl border-2 border-primary bg-brand-subtle/85 shadow-glow backdrop-blur-sm">
                    <div className="flex flex-col items-center gap-2 text-brand">
                        <Upload className="size-8 animate-pop" />
                        <p className="font-medium">Drop files or folders to upload them here</p>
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

interface Tree {
    files: { file: File; directory: string }[];
    directories: string[];
}

/** The files among dropped entries with the directory path each sits in, skipping hidden ones. */
async function readTree(entries: FileSystemEntry[], directory = ''): Promise<Tree> {
    const parts = await Promise.all(
        entries
            .filter((entry) => !entry.name.startsWith('.'))
            .map(async (entry): Promise<Tree> => {
                if (isFile(entry)) {
                    const file = await new Promise<File>((resolve, reject) => entry.file(resolve, reject));
                    return { files: [{ file, directory }], directories: [] };
                }
                if (!isDirectory(entry)) return { files: [], directories: [] };

                const path = directory ? `${directory}/${entry.name}` : entry.name;
                const inside = await readTree(await readDirectory(entry), path);
                return { files: inside.files, directories: [path, ...inside.directories] };
            }),
    );

    return { files: parts.flatMap((part) => part.files), directories: parts.flatMap((part) => part.directories) };
}

/** The files a directory picker chose, laid out by the path each one has inside the directory. */
function treeOf(chosen: FileList): Tree {
    const files: Tree['files'] = [];
    const directories = new Set<string>();
    for (const file of chosen) {
        const names = file.webkitRelativePath.split('/');
        if (names.some((name) => name.startsWith('.'))) continue;
        const directory = names.slice(0, -1);
        directory.forEach((_, index) => directories.add(directory.slice(0, index + 1).join('/')));
        files.push({ file, directory: directory.join('/') });
    }

    return { files, directories: [...directories] };
}

/** Browsers list a directory in batches, the last one empty. */
async function readDirectory(directory: FileSystemDirectoryEntry): Promise<FileSystemEntry[]> {
    const reader = directory.createReader();
    const entries: FileSystemEntry[] = [];
    let batch: FileSystemEntry[];
    do {
        batch = await new Promise<FileSystemEntry[]>((resolve, reject) => reader.readEntries(resolve, reject));
        entries.push(...batch);
    } while (batch.length > 0);

    return entries;
}

const isFile = (entry: FileSystemEntry): entry is FileSystemFileEntry => entry.isFile;
const isDirectory = (entry: FileSystemEntry): entry is FileSystemDirectoryEntry => entry.isDirectory;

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
