import { Link, router } from '@inertiajs/react';
import { ChevronDown, ChevronRight, Lock } from 'lucide-react';

import ConfirmButton from '@/components/confirm-button';
import FolderDialog from '@/components/folder-dialog';
import ShareDialog from '@/components/share-dialog';
import {
    Breadcrumb,
    BreadcrumbEllipsis,
    BreadcrumbItem,
    BreadcrumbList,
    BreadcrumbSeparator,
} from '@/components/ui/breadcrumb';
import { Button } from '@/components/ui/button';
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuItem,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { type MoveAssets, useAssetDropTarget } from '@/hooks/use-asset-drag';
import { cn } from '@/lib/utils';
import type { Folder, Visibility } from '@/types';

const VISIBLE_ANCESTORS = 2;

/** The open folder's path as the page title; its ancestors take dropped assets, and the folder itself opens its actions. */
export default function FolderPath({
    breadcrumbs,
    folder,
    canManage,
    defaultVisibility,
    onMove,
}: {
    breadcrumbs: Folder[];
    folder: Folder | null;
    canManage: boolean;
    defaultVisibility: Visibility;
    onMove?: MoveAssets;
}) {
    const ancestors = folder ? breadcrumbs.filter((crumb) => crumb.id !== folder.id) : [];
    const hidden = ancestors.length > VISIBLE_ANCESTORS ? ancestors.slice(0, -1) : [];
    const shown = ancestors.slice(hidden.length);

    return (
        <Breadcrumb className="-ml-2 w-full sm:-ml-4 min-w-0 sm:w-auto sm:flex-1">
            <BreadcrumbList className="flex-nowrap gap-0 text-xl sm:gap-0 sm:text-2xl">
                {folder && (
                    <>
                        <BreadcrumbItem className="shrink-0">
                            <Crumb folderId={null} name="Library" onMove={onMove} />
                        </BreadcrumbItem>
                        {hidden.length > 0 && (
                            <>
                                <Separator />
                                <BreadcrumbItem className="shrink-0">
                                    <HiddenAncestors folders={hidden} />
                                </BreadcrumbItem>
                            </>
                        )}
                        {shown.map((ancestor) => (
                            <span key={ancestor.id} className="contents">
                                <Separator />
                                <BreadcrumbItem className="min-w-0 shrink-[4]">
                                    <Crumb folderId={ancestor.id} name={ancestor.name} onMove={onMove} />
                                </BreadcrumbItem>
                            </span>
                        ))}
                        <Separator />
                    </>
                )}
                <BreadcrumbItem className="min-w-0 text-foreground" aria-current="page">
                    <h1 className="flex min-w-0 items-center gap-2">
                        {folder && canManage ? (
                            <FolderMenu folder={folder} defaultVisibility={defaultVisibility} />
                        ) : (
                            <span className="truncate px-2 py-1 sm:px-4">{folder?.name ?? 'Library'}</span>
                        )}
                        {folder?.visibility === 'private' && (
                            <Lock className="size-4 shrink-0 text-muted-foreground" aria-label="Private" />
                        )}
                    </h1>
                </BreadcrumbItem>
            </BreadcrumbList>
        </Breadcrumb>
    );
}

function Separator() {
    return (
        <BreadcrumbSeparator className="[&>svg]:size-5">
            <ChevronRight />
        </BreadcrumbSeparator>
    );
}

function Crumb({ folderId, name, onMove }: { folderId: number | null; name: string; onMove?: MoveAssets }) {
    const { over, handlers } = useAssetDropTarget(folderId, onMove);

    return (
        <Link
            href={folderId === null ? '/library' : `/library?folder=${folderId}`}
            className={cn(
                'block max-w-56 truncate rounded-full px-2 py-1 sm:px-4 transition-colors hover:bg-muted hover:text-foreground',
                over && 'bg-primary/10 text-foreground ring-2 ring-primary',
            )}
            {...handlers}
        >
            {name}
        </Link>
    );
}

function HiddenAncestors({ folders }: { folders: Folder[] }) {
    return (
        <DropdownMenu>
            <DropdownMenuTrigger
                className="rounded-full px-2 py-1 hover:bg-muted hover:text-foreground"
                aria-label="Show hidden folders"
            >
                <BreadcrumbEllipsis />
            </DropdownMenuTrigger>
            <DropdownMenuContent align="start">
                {folders.map((folder) => (
                    <DropdownMenuItem key={folder.id} asChild>
                        <Link href={`/library?folder=${folder.id}`}>{folder.name}</Link>
                    </DropdownMenuItem>
                ))}
            </DropdownMenuContent>
        </DropdownMenu>
    );
}

function FolderMenu({ folder, defaultVisibility }: { folder: Folder; defaultVisibility: Visibility }) {
    return (
        <DropdownMenu>
            <DropdownMenuTrigger asChild>
                <Button
                    variant="ghost"
                    className="h-auto min-w-0 shrink rounded-full px-2 py-1 sm:px-4 text-xl font-normal sm:text-2xl"
                    aria-label={`${folder.name} actions`}
                >
                    <span className="truncate">{folder.name}</span>
                    <ChevronDown className="size-5" />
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
