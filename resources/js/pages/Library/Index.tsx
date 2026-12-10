import { Link, router, usePage } from '@inertiajs/react';
import {
    FolderInput,
    Folder as FolderIcon,
    FolderPlus,
    Lock,
    MoreHorizontal,
    Search,
    Trash2,
    Upload,
    X,
} from 'lucide-react';
import { type FormEvent, useState } from 'react';

import AssetThumbnail from '@/components/asset-thumbnail';
import ConfirmButton from '@/components/confirm-button';
import FolderDialog from '@/components/folder-dialog';
import FolderSelect from '@/components/folder-select';
import Pagination from '@/components/pagination';
import ShareDialog from '@/components/share-dialog';
import { UploadZone } from '@/components/uploader';
import { Badge } from '@/components/ui/badge';
import {
    Breadcrumb,
    BreadcrumbItem,
    BreadcrumbLink,
    BreadcrumbList,
    BreadcrumbPage,
    BreadcrumbSeparator,
} from '@/components/ui/breadcrumb';
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
import {
    Dialog,
    DialogContent,
    DialogDescription,
    DialogFooter,
    DialogHeader,
    DialogTitle,
} from '@/components/ui/dialog';
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuItem,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { Input } from '@/components/ui/input';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import AppLayout from '@/layouts/app-layout';
import { formatBytes } from '@/lib/format';
import { cn } from '@/lib/utils';
import type { Asset, AssetKind, Folder, Paginated, SharedProps, Visibility } from '@/types';

export interface Props {
    folder: Folder | null;
    breadcrumbs: Folder[];
    folders: Folder[];
    tree: Folder[];
    assets: Paginated<Asset>;
    filters: { q: string | null; kind: AssetKind | null; tag: string | null };
    default_visibility: Visibility;
    max_upload_mb: number;
}

const ALL_KINDS = 'all';

export default function LibraryIndex(props: Props) {
    const { folder, breadcrumbs, folders, tree, assets, filters, default_visibility, max_upload_mb } = props;
    const { auth } = usePage<SharedProps>().props;
    const can = auth?.can;
    const canUpload = can?.upload_assets ?? false;
    const canSelect = Boolean(can?.edit_assets || can?.delete_assets);
    const [selected, setSelected] = useState<number[]>([]);
    const searching = Boolean(filters.q || filters.kind || filters.tag);

    function visit(overrides: Partial<Props['filters']>) {
        const query = { ...filters, ...overrides, folder: folder?.id };
        const params = Object.fromEntries(
            Object.entries(query).filter(([, value]) => value !== null && value !== '' && value !== undefined),
        );
        router.get('/library', params, { preserveState: true, preserveScroll: true, replace: true });
    }

    function toggle(id: number) {
        setSelected((current) => (current.includes(id) ? current.filter((item) => item !== id) : [...current, id]));
    }

    return (
        <AppLayout header={<LibraryBreadcrumbs breadcrumbs={breadcrumbs} />}>
            <UploadZone folderId={folder?.id ?? null} maxUploadMb={max_upload_mb} enabled={canUpload}>
                {(openPicker) => (
                    <>
                        <div className="flex flex-wrap items-center gap-2">
                            <div className="flex min-w-0 flex-1 items-center gap-2">
                                <h1 className="truncate text-xl font-semibold">{folder?.name ?? 'Library'}</h1>
                                {folder?.visibility === 'private' && (
                                    <Badge variant="secondary">
                                        <Lock /> Private
                                    </Badge>
                                )}
                                {folder && can?.manage_folders && (
                                    <FolderMenu folder={folder} defaultVisibility={default_visibility} />
                                )}
                            </div>
                            {can?.manage_folders && (
                                <FolderDialog
                                    parentId={folder?.id ?? null}
                                    defaultVisibility={folder?.visibility ?? default_visibility}
                                    trigger={
                                        <Button variant="outline">
                                            <FolderPlus /> New folder
                                        </Button>
                                    }
                                />
                            )}
                            {canUpload && (
                                <Button onClick={openPicker}>
                                    <Upload /> Upload
                                </Button>
                            )}
                        </div>

                        <Filters filters={filters} onChange={visit} />

                        {!searching && folders.length > 0 && (
                            <section className="grid grid-cols-2 gap-3 sm:grid-cols-3 lg:grid-cols-4 xl:grid-cols-6">
                                {folders.map((child) => (
                                    <Link
                                        key={child.id}
                                        href={`/library?folder=${child.id}`}
                                        className="flex items-center gap-3 rounded-xl border bg-card p-3 text-sm transition-colors hover:bg-muted"
                                    >
                                        <FolderIcon className="size-5 shrink-0 fill-muted-foreground/20 text-muted-foreground" />
                                        <span className="min-w-0 flex-1 truncate font-medium">{child.name}</span>
                                        {child.visibility === 'private' && (
                                            <Lock className="size-3.5 text-muted-foreground" />
                                        )}
                                    </Link>
                                ))}
                            </section>
                        )}

                        {assets.data.length === 0 ? (
                            <EmptyState searching={searching} canUpload={canUpload} onUpload={openPicker} />
                        ) : (
                            <section className="grid grid-cols-2 gap-4 sm:grid-cols-3 lg:grid-cols-4 xl:grid-cols-6">
                                {assets.data.map((asset) => (
                                    <AssetCard
                                        key={asset.id}
                                        asset={asset}
                                        selectable={canSelect}
                                        selected={selected.includes(asset.id)}
                                        onToggle={() => toggle(asset.id)}
                                        onTag={(tag) => visit({ tag })}
                                    />
                                ))}
                            </section>
                        )}

                        <Pagination links={assets.links} />

                        {selected.length > 0 && (
                            <SelectionBar
                                selected={selected}
                                tree={tree}
                                canMove={can?.edit_assets ?? false}
                                canTrash={can?.delete_assets ?? false}
                                onClear={() => setSelected([])}
                            />
                        )}
                    </>
                )}
            </UploadZone>
        </AppLayout>
    );
}

function LibraryBreadcrumbs({ breadcrumbs }: { breadcrumbs: Folder[] }) {
    return (
        <Breadcrumb>
            <BreadcrumbList>
                <BreadcrumbItem>
                    {breadcrumbs.length ? (
                        <BreadcrumbLink asChild>
                            <Link href="/library">Library</Link>
                        </BreadcrumbLink>
                    ) : (
                        <BreadcrumbPage>Library</BreadcrumbPage>
                    )}
                </BreadcrumbItem>
                {breadcrumbs.map((crumb, index) => (
                    <span key={crumb.id} className="contents">
                        <BreadcrumbSeparator />
                        <BreadcrumbItem>
                            {index === breadcrumbs.length - 1 ? (
                                <BreadcrumbPage>{crumb.name}</BreadcrumbPage>
                            ) : (
                                <BreadcrumbLink asChild>
                                    <Link href={`/library?folder=${crumb.id}`}>{crumb.name}</Link>
                                </BreadcrumbLink>
                            )}
                        </BreadcrumbItem>
                    </span>
                ))}
            </BreadcrumbList>
        </Breadcrumb>
    );
}

function Filters({
    filters,
    onChange,
}: {
    filters: Props['filters'];
    onChange: (overrides: Partial<Props['filters']>) => void;
}) {
    const [query, setQuery] = useState(filters.q ?? '');

    function submit(event: FormEvent) {
        event.preventDefault();
        onChange({ q: query || null });
    }

    return (
        <div className="flex flex-wrap items-center gap-2">
            <form onSubmit={submit} className="relative min-w-56 flex-1 sm:max-w-sm">
                <Search className="absolute top-1/2 left-2.5 size-4 -translate-y-1/2 text-muted-foreground" />
                <Input
                    value={query}
                    onChange={(event) => setQuery(event.target.value)}
                    placeholder="Search titles and file names"
                    className="pl-8"
                />
            </form>
            <Select
                value={filters.kind ?? ALL_KINDS}
                onValueChange={(kind) => onChange({ kind: kind === ALL_KINDS ? null : (kind as AssetKind) })}
            >
                <SelectTrigger className="w-36">
                    <SelectValue />
                </SelectTrigger>
                <SelectContent>
                    <SelectItem value={ALL_KINDS}>All types</SelectItem>
                    <SelectItem value="image">Images</SelectItem>
                    <SelectItem value="video">Videos</SelectItem>
                    <SelectItem value="audio">Audio</SelectItem>
                    <SelectItem value="document">Documents</SelectItem>
                    <SelectItem value="other">Other</SelectItem>
                </SelectContent>
            </Select>
            {filters.tag && (
                <Badge variant="secondary" className="gap-1">
                    Tag: {filters.tag}
                    <button type="button" onClick={() => onChange({ tag: null })} aria-label="Remove tag filter">
                        <X className="size-3" />
                    </button>
                </Badge>
            )}
            {(filters.q || filters.kind || filters.tag) && (
                <Button
                    variant="ghost"
                    size="sm"
                    onClick={() => {
                        setQuery('');
                        onChange({ q: null, kind: null, tag: null });
                    }}
                >
                    Clear filters
                </Button>
            )}
        </div>
    );
}

function AssetCard({
    asset,
    selectable,
    selected,
    onToggle,
    onTag,
}: {
    asset: Asset;
    selectable: boolean;
    selected: boolean;
    onToggle: () => void;
    onTag: (tag: string) => void;
}) {
    return (
        <div
            className={cn(
                'group relative flex flex-col overflow-hidden rounded-xl border bg-card transition-shadow hover:shadow-md',
                selected && 'ring-2 ring-primary',
            )}
        >
            <Link href={`/assets/${asset.id}`} className="aspect-square overflow-hidden bg-muted">
                <AssetThumbnail asset={asset} className="transition-transform group-hover:scale-[1.02]" />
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
                <Lock className="absolute top-2.5 right-2.5 size-4 rounded bg-background/90 p-0.5 text-muted-foreground" />
            )}
            <div className="flex flex-col gap-1 p-2.5">
                <Link href={`/assets/${asset.id}`} className="truncate text-sm font-medium" title={asset.title}>
                    {asset.title}
                </Link>
                <p className="truncate text-xs text-muted-foreground">
                    {asset.extension.toUpperCase()} · {formatBytes(asset.size)}
                    {asset.width && asset.height ? ` · ${asset.width}×${asset.height}` : ''}
                </p>
                {asset.tags.length > 0 && (
                    <div className="flex flex-wrap gap-1">
                        {asset.tags.slice(0, 3).map((tag) => (
                            <button key={tag} type="button" onClick={() => onTag(tag)}>
                                <Badge variant="outline" className="text-[10px]">
                                    {tag}
                                </Badge>
                            </button>
                        ))}
                    </div>
                )}
            </div>
        </div>
    );
}

function FolderMenu({ folder, defaultVisibility }: { folder: Folder; defaultVisibility: Visibility }) {
    return (
        <DropdownMenu>
            <DropdownMenuTrigger asChild>
                <Button variant="ghost" size="icon-sm" aria-label="Folder actions">
                    <MoreHorizontal />
                </Button>
            </DropdownMenuTrigger>
            <DropdownMenuContent align="start">
                <FolderDialog
                    folder={folder}
                    defaultVisibility={defaultVisibility}
                    trigger={
                        <DropdownMenuItem onSelect={(event) => event.preventDefault()}>Edit folder</DropdownMenuItem>
                    }
                />
                <ShareDialog
                    target={{ folder_id: folder.id }}
                    defaultName={folder.name}
                    trigger={
                        <DropdownMenuItem onSelect={(event) => event.preventDefault()}>Share folder</DropdownMenuItem>
                    }
                />
                <ConfirmButton
                    trigger={
                        <DropdownMenuItem variant="destructive" onSelect={(event) => event.preventDefault()}>
                            Delete folder
                        </DropdownMenuItem>
                    }
                    title={`Delete “${folder.name}”?`}
                    description="Its subfolders are deleted too, and every asset inside moves to the trash."
                    action="Delete folder"
                    onConfirm={() => router.delete(`/folders/${folder.id}`)}
                />
            </DropdownMenuContent>
        </DropdownMenu>
    );
}

function SelectionBar({
    selected,
    tree,
    canMove,
    canTrash,
    onClear,
}: {
    selected: number[];
    tree: Folder[];
    canMove: boolean;
    canTrash: boolean;
    onClear: () => void;
}) {
    const [moving, setMoving] = useState(false);
    const [target, setTarget] = useState<number | null>(null);

    function move() {
        router.patch(
            '/asset-batch',
            { ids: selected, folder_id: target },
            { preserveScroll: true, onSuccess: () => (setMoving(false), onClear()) },
        );
    }

    return (
        <div className="sticky bottom-4 z-10 mx-auto flex items-center gap-2 rounded-xl border bg-popover p-2 pl-4 shadow-lg">
            <span className="text-sm font-medium">{selected.length} selected</span>
            {canMove && (
                <Button variant="outline" size="sm" onClick={() => setMoving(true)}>
                    <FolderInput /> Move
                </Button>
            )}
            {canTrash && (
                <ConfirmButton
                    trigger={
                        <Button variant="destructive" size="sm">
                            <Trash2 /> Trash
                        </Button>
                    }
                    title={`Move ${selected.length} assets to the trash?`}
                    description="You can restore them from the trash until it is emptied."
                    action="Move to trash"
                    onConfirm={() =>
                        router.delete('/asset-batch', {
                            data: { ids: selected },
                            preserveScroll: true,
                            onSuccess: onClear,
                        })
                    }
                />
            )}
            <Button variant="ghost" size="icon-sm" onClick={onClear} aria-label="Clear selection">
                <X />
            </Button>
            <Dialog open={moving} onOpenChange={setMoving}>
                <DialogContent>
                    <DialogHeader>
                        <DialogTitle>Move {selected.length} assets</DialogTitle>
                        <DialogDescription>Assets follow the visibility of the folder they move to.</DialogDescription>
                    </DialogHeader>
                    <FolderSelect folders={tree} value={target} onChange={setTarget} />
                    <DialogFooter>
                        <Button onClick={move}>Move</Button>
                    </DialogFooter>
                </DialogContent>
            </Dialog>
        </div>
    );
}

function EmptyState({
    searching,
    canUpload,
    onUpload,
}: {
    searching: boolean;
    canUpload: boolean;
    onUpload: () => void;
}) {
    return (
        <div className="flex flex-1 flex-col items-center justify-center gap-3 rounded-xl border border-dashed p-12 text-center">
            <Upload className="size-8 text-muted-foreground" />
            <div>
                <p className="font-medium">{searching ? 'No assets match these filters' : 'This folder is empty'}</p>
                <p className="text-sm text-muted-foreground">
                    {searching
                        ? 'Try another search, or clear the filters.'
                        : canUpload
                          ? 'Drop files anywhere on this page, or choose them from your computer.'
                          : 'People who can upload will add files here.'}
                </p>
            </div>
            {!searching && canUpload && (
                <Button onClick={onUpload}>
                    <Upload /> Choose files
                </Button>
            )}
        </div>
    );
}
