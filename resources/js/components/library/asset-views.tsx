import { Link } from '@inertiajs/react';
import { Check, Folder as FolderIcon, LayoutGrid, List, Lock, MoreVertical } from 'lucide-react';
import { type DragEvent, type ReactNode, useState } from 'react';

import AssetThumbnail from '@/components/asset-thumbnail';
import { type MoveAssets, useAssetDropTarget } from '@/components/library/asset-drag';
import AssetMenu from '@/components/library/asset-menu';
import FolderMenu from '@/components/library/folder-menu';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import { formatBytes, formatDate } from '@/lib/format';
import { cn } from '@/lib/utils';
import type { Asset, Folder, Person } from '@/types';

export type LibraryView = 'grid' | 'list';

export interface LibraryItems {
    folders: Folder[];
    assets: Asset[];
    people: Person[];
    tree: Folder[];
    selected: number[];
    dragged: number[];
    onToggle: (id: number) => void;
    onToggleAll: (select: boolean) => void;
    onTag: (tag: string) => void;
    onMove?: MoveAssets;
    onTrash?: (ids: number[]) => void;
    manageFolders: boolean;
    onDragStart: (event: DragEvent, id: number) => void;
    onDragEnd: () => void;
}

const VIEW_KEY = 'library-view';

function storedView(): LibraryView {
    try {
        return localStorage.getItem(VIEW_KEY) === 'list' ? 'list' : 'grid';
    } catch {
        return 'grid';
    }
}

/** The layout the viewer last picked, remembered in this browser. */
export function useLibraryView() {
    const [view, setView] = useState<LibraryView>(storedView);

    function change(next: LibraryView) {
        try {
            localStorage.setItem(VIEW_KEY, next);
        } catch {
            // Private windows may refuse storage; the choice then lasts for this page only.
        }
        setView(next);
    }

    return [view, change] as const;
}

export function ViewToggle({ view, onChange }: { view: LibraryView; onChange: (view: LibraryView) => void }) {
    const options = [
        { value: 'list', label: 'List', icon: List },
        { value: 'grid', label: 'Grid', icon: LayoutGrid },
    ] as const;

    return (
        <div role="radiogroup" aria-label="Layout" className="flex h-8 rounded-full border">
            {options.map(({ value, label, icon: Icon }) => (
                <button
                    key={value}
                    type="button"
                    role="radio"
                    aria-checked={view === value}
                    aria-label={label}
                    title={label}
                    onClick={() => onChange(value)}
                    className={cn(
                        'flex w-13 items-center justify-center gap-0.5 transition-colors first:rounded-l-full last:rounded-r-full hover:bg-muted focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none',
                        view === value && 'bg-primary/15 text-foreground hover:bg-primary/20',
                    )}
                >
                    {view === value && <Check className="size-3.5" />}
                    <Icon className="size-4" />
                </button>
            ))}
        </div>
    );
}

export function AssetGrid({
    folders,
    assets,
    tree,
    selected,
    dragged,
    onToggle,
    onTag,
    onMove,
    onTrash,
    manageFolders,
    onDragStart,
    onDragEnd,
}: LibraryItems) {
    return (
        <>
            {folders.length > 0 && (
                <section className="grid grid-cols-2 gap-3 sm:grid-cols-3 lg:grid-cols-4 xl:grid-cols-6">
                    {folders.map((folder) => (
                        <FolderTile
                            key={folder.id}
                            folder={folder}
                            tree={tree}
                            onMove={onMove}
                            manageFolders={manageFolders}
                        />
                    ))}
                </section>
            )}
            {assets.length > 0 && (
                <section className="grid grid-cols-2 gap-4 sm:grid-cols-3 lg:grid-cols-4 xl:grid-cols-6">
                    {assets.map((asset) => (
                        <AssetCard
                            key={asset.id}
                            asset={asset}
                            selectable={Boolean(onMove || onTrash)}
                            selected={selected.includes(asset.id)}
                            onToggle={() => onToggle(asset.id)}
                            onTag={onTag}
                            menu={
                                <AssetMenu
                                    asset={asset}
                                    tree={tree}
                                    onMove={onMove}
                                    onTrash={onTrash}
                                    className="-mr-1.5"
                                />
                            }
                            draggable={onMove !== undefined}
                            dragging={dragged.includes(asset.id)}
                            onDragStart={(event) => onDragStart(event, asset.id)}
                            onDragEnd={onDragEnd}
                        />
                    ))}
                </section>
            )}
        </>
    );
}

export function AssetList({
    folders,
    assets,
    people,
    tree,
    selected,
    dragged,
    onToggle,
    onToggleAll,
    onTag,
    onMove,
    onTrash,
    manageFolders,
    onDragStart,
    onDragEnd,
}: LibraryItems) {
    const selectable = Boolean(onMove || onTrash);
    const uploader = (id: number | null) => people.find((person) => person.id === id)?.name ?? '—';
    const selectedHere = assets.filter((asset) => selected.includes(asset.id)).length;

    return (
        <Table>
            <TableHeader>
                <TableRow className="hover:bg-transparent">
                    {selectable && (
                        <TableHead className="w-10">
                            <Checkbox
                                checked={
                                    selectedHere === 0 ? false : selectedHere === assets.length ? true : 'indeterminate'
                                }
                                onCheckedChange={(checked) => onToggleAll(checked === true)}
                                disabled={assets.length === 0}
                                aria-label="Select all"
                            />
                        </TableHead>
                    )}
                    <TableHead>Name</TableHead>
                    <TableHead className="hidden md:table-cell">Uploaded by</TableHead>
                    <TableHead className="hidden xl:table-cell">Tags</TableHead>
                    <TableHead>Type</TableHead>
                    <TableHead className="hidden sm:table-cell">Size</TableHead>
                    <TableHead className="hidden lg:table-cell">Dimensions</TableHead>
                    <TableHead className="hidden md:table-cell">Modified</TableHead>
                    <TableHead className="w-10">
                        <span className="sr-only">Actions</span>
                    </TableHead>
                </TableRow>
            </TableHeader>
            <TableBody>
                {folders.map((folder) => (
                    <FolderRow
                        key={folder.id}
                        folder={folder}
                        tree={tree}
                        selectable={selectable}
                        onMove={onMove}
                        manageFolders={manageFolders}
                    />
                ))}
                {assets.map((asset) => {
                    const draggable = onMove !== undefined;
                    return (
                        <TableRow
                            key={asset.id}
                            data-state={selected.includes(asset.id) ? 'selected' : undefined}
                            className={cn(
                                'data-[state=selected]:bg-primary/10',
                                dragged.includes(asset.id) && 'opacity-50',
                            )}
                            draggable={draggable}
                            onDragStart={draggable ? (event) => onDragStart(event, asset.id) : undefined}
                            onDragEnd={onDragEnd}
                        >
                            {selectable && (
                                <TableCell>
                                    <Checkbox
                                        checked={selected.includes(asset.id)}
                                        onCheckedChange={() => onToggle(asset.id)}
                                        aria-label={`Select ${asset.title}`}
                                    />
                                </TableCell>
                            )}
                            <TableCell className="w-full max-w-0">
                                <Link
                                    href={`/assets/${asset.id}`}
                                    draggable={false}
                                    className="flex items-center gap-3 font-medium"
                                    title={asset.title}
                                >
                                    <span
                                        aria-hidden
                                        className="size-9 shrink-0 overflow-hidden rounded-md bg-muted [&_svg]:size-5 [&_span]:hidden"
                                    >
                                        <AssetThumbnail asset={asset} className="pointer-events-none" />
                                    </span>
                                    <span className="truncate">{asset.title}</span>
                                    {asset.visibility === 'private' && <PrivateIcon />}
                                </Link>
                            </TableCell>
                            <TableCell className="hidden text-muted-foreground md:table-cell">
                                {uploader(asset.uploaded_by)}
                            </TableCell>
                            <TableCell className="hidden xl:table-cell">
                                <Tags tags={asset.tags} onTag={onTag} className="flex-nowrap" />
                            </TableCell>
                            <TableCell className="text-muted-foreground uppercase">{asset.extension}</TableCell>
                            <TableCell className="hidden text-muted-foreground sm:table-cell">
                                {formatBytes(asset.size)}
                            </TableCell>
                            <TableCell className="hidden text-muted-foreground lg:table-cell">
                                {asset.width && asset.height ? `${asset.width}×${asset.height}` : '—'}
                            </TableCell>
                            <TableCell className="hidden text-muted-foreground md:table-cell">
                                {formatDate(asset.updated_at)}
                            </TableCell>
                            <TableCell className="text-right">
                                <AssetMenu asset={asset} tree={tree} onMove={onMove} onTrash={onTrash} />
                            </TableCell>
                        </TableRow>
                    );
                })}
            </TableBody>
        </Table>
    );
}

interface FolderItem {
    folder: Folder;
    tree: Folder[];
    onMove?: MoveAssets;
    manageFolders: boolean;
}

function FolderActions({ folder, tree }: { folder: Folder; tree: Folder[] }) {
    return (
        <FolderMenu
            folder={folder}
            tree={tree}
            withOpen
            trigger={
                <Button
                    variant="ghost"
                    size="icon-sm"
                    aria-label={`More actions for folder ${folder.name}`}
                    title="More actions"
                    className="shrink-0 text-muted-foreground"
                >
                    <MoreVertical />
                </Button>
            }
        />
    );
}

function FolderTile({ folder, tree, onMove, manageFolders }: FolderItem) {
    const { over, handlers } = useAssetDropTarget(folder.id, onMove);

    return (
        <div
            className={cn(
                'flex items-center rounded-xl border bg-card pr-1.5 text-sm transition-colors hover:bg-muted',
                over && 'border-primary bg-primary/10 ring-2 ring-primary',
            )}
            {...handlers}
        >
            <Link href={`/library?folder=${folder.id}`} className="flex min-w-0 flex-1 items-center gap-3 p-3">
                <FolderIcon className="size-5 shrink-0 fill-muted-foreground/20 text-muted-foreground" />
                <span className="min-w-0 flex-1 truncate font-medium">{folder.name}</span>
                {folder.visibility === 'private' && <PrivateIcon />}
            </Link>
            {manageFolders && <FolderActions folder={folder} tree={tree} />}
        </div>
    );
}

function FolderRow({ folder, tree, onMove, manageFolders, selectable }: FolderItem & { selectable: boolean }) {
    const { over, handlers } = useAssetDropTarget(folder.id, onMove);

    return (
        <TableRow className={cn(over && 'bg-primary/10 outline-2 -outline-offset-2 outline-primary')} {...handlers}>
            {selectable && <TableCell />}
            <TableCell className="w-full max-w-0">
                <Link href={`/library?folder=${folder.id}`} className="flex items-center gap-3 font-medium">
                    <span className="flex size-9 shrink-0 items-center justify-center">
                        <FolderIcon className="size-5 fill-muted-foreground/20 text-muted-foreground" />
                    </span>
                    <span className="truncate">{folder.name}</span>
                    {folder.visibility === 'private' && <PrivateIcon />}
                </Link>
            </TableCell>
            <TableCell className="hidden md:table-cell" />
            <TableCell className="hidden xl:table-cell" />
            <TableCell className="text-muted-foreground">Folder</TableCell>
            <TableCell className="hidden sm:table-cell" />
            <TableCell className="hidden lg:table-cell" />
            <TableCell className="hidden text-muted-foreground md:table-cell">
                {formatDate(folder.updated_at)}
            </TableCell>
            <TableCell className="text-right">
                {manageFolders && <FolderActions folder={folder} tree={tree} />}
            </TableCell>
        </TableRow>
    );
}

function AssetCard({
    asset,
    selectable,
    selected,
    onToggle,
    onTag,
    menu,
    draggable,
    dragging,
    onDragStart,
    onDragEnd,
}: {
    asset: Asset;
    selectable: boolean;
    selected: boolean;
    onToggle: () => void;
    onTag: (tag: string) => void;
    menu: ReactNode;
    draggable: boolean;
    dragging: boolean;
    onDragStart: (event: DragEvent) => void;
    onDragEnd: () => void;
}) {
    return (
        <div
            className={cn(
                'group relative flex flex-col overflow-hidden rounded-xl border bg-card transition hover:shadow-md',
                selected && 'ring-2 ring-primary',
                dragging && 'opacity-50',
            )}
            draggable={draggable}
            onDragStart={draggable ? onDragStart : undefined}
            onDragEnd={onDragEnd}
        >
            <Link href={`/assets/${asset.id}`} draggable={false} className="aspect-square overflow-hidden bg-muted">
                <AssetThumbnail
                    asset={asset}
                    className="pointer-events-none transition-transform group-hover:scale-[1.02]"
                />
            </Link>
            {selectable && (
                <div
                    className={cn(
                        'absolute top-2 left-2 rounded-md bg-background/90 p-1 opacity-0 shadow-sm transition-opacity group-hover:opacity-100',
                        selected && 'opacity-100',
                    )}
                >
                    <Checkbox checked={selected} onCheckedChange={onToggle} aria-label={`Select ${asset.title}`} />
                </div>
            )}
            {asset.visibility === 'private' && (
                <PrivateIcon className="absolute top-2.5 right-2.5 size-4 rounded bg-background/90 p-0.5" />
            )}
            <div className="flex flex-col gap-1 p-2.5">
                <div className="flex items-center gap-1">
                    <Link
                        href={`/assets/${asset.id}`}
                        draggable={false}
                        className="min-w-0 flex-1 truncate text-sm font-medium"
                        title={asset.title}
                    >
                        {asset.title}
                    </Link>
                    {menu}
                </div>
                <p className="truncate text-xs text-muted-foreground">
                    {asset.extension.toUpperCase()} · {formatBytes(asset.size)}
                    {asset.width && asset.height ? ` · ${asset.width}×${asset.height}` : ''}
                </p>
                {asset.tags.length > 0 && <Tags tags={asset.tags} onTag={onTag} />}
            </div>
        </div>
    );
}

function Tags({ tags, onTag, className }: { tags: string[]; onTag: (tag: string) => void; className?: string }) {
    return (
        <div className={cn('flex flex-wrap gap-1', className)}>
            {tags.slice(0, 3).map((tag) => (
                <button key={tag} type="button" onClick={() => onTag(tag)}>
                    <Badge variant="outline" className="text-[10px]">
                        {tag}
                    </Badge>
                </button>
            ))}
        </div>
    );
}

function PrivateIcon({ className }: { className?: string }) {
    return (
        <Lock role="img" aria-label="Private" className={cn('size-3.5 shrink-0 text-muted-foreground', className)} />
    );
}
