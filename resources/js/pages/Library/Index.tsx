import { router, usePage } from '@inertiajs/react';
import { ChevronDown, FileUp, FolderInput, FolderPlus, FolderUp, Trash2, Upload, X } from 'lucide-react';
import { useState } from 'react';

import EmptyState from '@/components/empty-state';
import ConfirmButton from '@/components/confirm-button';
import FolderDialog from '@/components/folder-dialog';
import { AssetGrid, AssetList, type LibraryItems, useLibraryView, ViewToggle } from '@/components/library/asset-views';
import Filters, { type LibraryFilters } from '@/components/library/filters';
import FolderPath from '@/components/library/folder-path';
import MoveDialog from '@/components/library/move-dialog';
import { PaginationFooter } from '@/components/pagination';
import { UploadZone, type UploadPickers } from '@/components/uploader';
import { Button } from '@/components/ui/button';
import { ButtonGroup } from '@/components/ui/button-group';
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuItem,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { type MoveAssets, startAssetDrag } from '@/components/library/asset-drag';
import AppLayout from '@/layouts/app-layout';
import type { Asset, Folder, Paginated, Person, SharedProps, Visibility } from '@/types';

export interface Props {
    folder: Folder | null;
    breadcrumbs: Folder[];
    folders: Folder[];
    tree: Folder[];
    assets: Paginated<Asset>;
    filters: LibraryFilters;
    people: Person[];
    default_visibility: Visibility;
    max_upload_mb: number;
}

export default function LibraryIndex(props: Props) {
    const { folder, breadcrumbs, folders, tree, assets, filters, people, default_visibility, max_upload_mb } = props;
    const { auth } = usePage<SharedProps>().props;
    const can = auth?.can;
    const canUpload = can?.upload_assets ?? false;
    const [view, setView] = useLibraryView();
    const [selected, setSelected] = useState<number[]>([]);
    const [dragged, setDragged] = useState<number[]>([]);
    const searching = Object.values(filters).some((value) => value !== null && value !== '');
    const shownFolders = searching ? [] : folders;

    function visit(overrides: Partial<Props['filters']>) {
        const query = { ...filters, ...overrides, folder: folder?.id };
        const params = Object.fromEntries(
            Object.entries(query).filter(([, value]) => value !== null && value !== '' && value !== undefined),
        );
        router.get('/library', params, { preserveState: true, preserveScroll: true, replace: true });
    }

    function unselect(ids: number[]) {
        setSelected((current) => current.filter((id) => !ids.includes(id)));
    }

    const moveAssets: MoveAssets | undefined = can?.edit_assets
        ? (ids, folderId) =>
              router.patch(
                  '/asset-batch',
                  { ids, folder_id: folderId },
                  { preserveScroll: true, onSuccess: () => unselect(ids) },
              )
        : undefined;

    const trashAssets = can?.delete_assets
        ? (ids: number[]) =>
              router.delete('/asset-batch', {
                  data: { ids },
                  preserveScroll: true,
                  onSuccess: () => unselect(ids),
              })
        : undefined;

    const items: LibraryItems = {
        folders: shownFolders,
        assets: assets.data,
        people,
        selected,
        dragged,
        onToggle: (id) =>
            setSelected((current) => (current.includes(id) ? current.filter((item) => item !== id) : [...current, id])),
        onToggleAll: (select) => {
            const ids = assets.data.map((asset) => asset.id);
            setSelected((current) =>
                select ? [...new Set([...current, ...ids])] : current.filter((id) => !ids.includes(id)),
            );
        },
        onTag: (tag) => visit({ tag }),
        tree,
        onMove: moveAssets,
        onTrash: trashAssets,
        manageFolders: can?.manage_folders ?? false,
        onDragStart: (event, id) => {
            const ids = selected.includes(id) ? selected : [id];
            startAssetDrag(event, ids);
            // Chrome cancels a drag when its source re-renders during dragstart.
            requestAnimationFrame(() => setDragged(ids));
        },
        onDragEnd: () => setDragged([]),
    };
    const empty = assets.data.length === 0 && shownFolders.length === 0;

    return (
        <AppLayout>
            <UploadZone folderId={folder?.id ?? null} maxUploadMb={max_upload_mb} enabled={canUpload}>
                {(pickers) => (
                    <>
                        <div className="flex flex-wrap items-center gap-2">
                            <FolderPath
                                breadcrumbs={breadcrumbs}
                                folder={folder}
                                tree={tree}
                                canManage={can?.manage_folders ?? false}
                                onMove={moveAssets}
                            />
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
                            {canUpload && <UploadButton pickers={pickers} withFolders={can?.manage_folders ?? false} />}
                            <ViewToggle view={view} onChange={setView} />
                        </div>

                        <Filters filters={filters} people={people} onChange={visit} />

                        {empty ? (
                            <LibraryEmptyState
                                searching={searching}
                                canUpload={canUpload}
                                onUpload={pickers.chooseFiles}
                            />
                        ) : view === 'list' ? (
                            <AssetList {...items} />
                        ) : (
                            <AssetGrid {...items} />
                        )}

                        <PaginationFooter page={assets} />

                        {selected.length > 0 && (
                            <SelectionBar
                                selected={selected}
                                tree={tree}
                                onMove={moveAssets}
                                onTrash={trashAssets}
                                onClear={() => setSelected([])}
                            />
                        )}
                    </>
                )}
            </UploadZone>
        </AppLayout>
    );
}

function SelectionBar({
    selected,
    tree,
    onMove,
    onTrash,
    onClear,
}: {
    selected: number[];
    tree: Folder[];
    onMove?: MoveAssets;
    onTrash?: (ids: number[]) => void;
    onClear: () => void;
}) {
    const count = selected.length === 1 ? '1 asset' : `${selected.length} assets`;

    return (
        <div className="sticky bottom-4 z-10 mx-auto flex items-center gap-2 rounded-xl border bg-popover p-2 pl-4 shadow-popover">
            <span className="text-sm font-medium">{selected.length} selected</span>
            {onMove && (
                <MoveDialog
                    title={`Move ${count}`}
                    tree={tree}
                    onMove={(folderId) => onMove(selected, folderId)}
                    trigger={
                        <Button variant="outline" size="sm">
                            <FolderInput /> Move
                        </Button>
                    }
                />
            )}
            {onTrash && (
                <ConfirmButton
                    trigger={
                        <Button variant="destructive" size="sm">
                            <Trash2 /> Trash
                        </Button>
                    }
                    title={`Move ${count} to the trash?`}
                    description="Their URLs stop working right away. You can restore them from the trash."
                    action="Move to trash"
                    onConfirm={() => onTrash(selected)}
                />
            )}
            <Button variant="ghost" size="icon-sm" onClick={onClear} aria-label="Clear selection">
                <X />
            </Button>
        </div>
    );
}

/** Uploads files, or from its menu a whole directory, for people who can create the folders it becomes. */
function UploadButton({ pickers, withFolders }: { pickers: UploadPickers; withFolders: boolean }) {
    const upload = (
        <Button onClick={pickers.chooseFiles}>
            <Upload /> Upload
        </Button>
    );
    if (!withFolders) return upload;

    return (
        <ButtonGroup>
            {upload}
            <DropdownMenu>
                <DropdownMenuTrigger asChild>
                    <Button size="icon" className="w-7" aria-label="More ways to upload">
                        <ChevronDown />
                    </Button>
                </DropdownMenuTrigger>
                <DropdownMenuContent align="end">
                    <DropdownMenuItem onSelect={pickers.chooseFiles}>
                        <FileUp /> Files
                    </DropdownMenuItem>
                    <DropdownMenuItem onSelect={pickers.chooseFolder}>
                        <FolderUp /> Folder
                    </DropdownMenuItem>
                </DropdownMenuContent>
            </DropdownMenu>
        </ButtonGroup>
    );
}

function LibraryEmptyState({
    searching,
    canUpload,
    onUpload,
}: {
    searching: boolean;
    canUpload: boolean;
    onUpload: () => void;
}) {
    return (
        <EmptyState
            icon={Upload}
            title={searching ? 'No assets match these filters' : 'This folder is empty'}
            action={
                !searching &&
                canUpload && (
                    <Button onClick={onUpload}>
                        <Upload /> Choose files
                    </Button>
                )
            }
            className="flex-1"
        >
            {searching
                ? 'Try another search, or clear the filters.'
                : canUpload
                  ? 'Drop files or folders anywhere on this page, or choose files from your computer.'
                  : 'People who can upload will add files here.'}
        </EmptyState>
    );
}
