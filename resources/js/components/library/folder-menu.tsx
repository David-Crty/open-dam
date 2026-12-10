import { Link, router } from '@inertiajs/react';
import { ExternalLink, Pencil, Share2, Trash2 } from 'lucide-react';
import type { ReactNode } from 'react';

import ConfirmButton from '@/components/confirm-button';
import FolderDialog from '@/components/folder-dialog';
import ShareDialog from '@/components/share-dialog';
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuItem,
    DropdownMenuSeparator,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import type { Folder, Visibility } from '@/types';

/** What deleting a folder takes with it: its subfolders, and the assets in all of them. */
export function folderContents(tree: Folder[], id: number) {
    const ids = new Set([id]);
    // The tree is sorted by name, not depth, so repeat until no deeper subfolder is found.
    let size = 0;
    while (size !== ids.size) {
        size = ids.size;
        for (const folder of tree) {
            if (folder.parent_id !== null && ids.has(folder.parent_id)) ids.add(folder.id);
        }
    }

    return {
        folders: ids.size - 1,
        assets: tree
            .filter((folder) => ids.has(folder.id))
            .reduce((sum, folder) => sum + (folder.assets_count ?? 0), 0),
    };
}

export function deleteFolderDescription({ folders, assets }: { folders: number; assets: number }) {
    const sentences = [];
    if (folders > 0) {
        sentences.push(
            folders === 1 ? 'Its subfolder will be deleted too.' : `Its ${folders} subfolders will be deleted too.`,
        );
    }
    if (assets > 0) {
        const inside = assets === 1 ? 'The asset inside' : `All ${assets} assets inside`;
        const them = assets === 1 ? 'it' : 'them';
        sentences.push(
            `${inside} will be deleted as well; you can restore ${them} from the trash until it is emptied.`,
        );
    }

    return sentences.join(' ') || 'The folder is empty, so nothing else is deleted.';
}

/** A folder's actions for people who manage folders: open, edit, share, and delete it. */
export default function FolderMenu({
    folder,
    tree,
    defaultVisibility,
    trigger,
    withOpen = false,
}: {
    folder: Folder;
    tree: Folder[];
    defaultVisibility: Visibility;
    trigger: ReactNode;
    withOpen?: boolean;
}) {
    const keepOpen = (event: Event) => event.preventDefault();

    return (
        <DropdownMenu>
            <DropdownMenuTrigger asChild>{trigger}</DropdownMenuTrigger>
            <DropdownMenuContent align="start" className="min-w-44">
                {withOpen && (
                    <DropdownMenuItem asChild>
                        <Link href={`/library?folder=${folder.id}`}>
                            <ExternalLink /> Open
                        </Link>
                    </DropdownMenuItem>
                )}
                <FolderDialog
                    folder={folder}
                    defaultVisibility={defaultVisibility}
                    trigger={
                        <DropdownMenuItem onSelect={keepOpen}>
                            <Pencil /> Edit folder
                        </DropdownMenuItem>
                    }
                />
                <ShareDialog
                    target={{ folder_id: folder.id }}
                    defaultName={folder.name}
                    trigger={
                        <DropdownMenuItem onSelect={keepOpen}>
                            <Share2 /> Share folder
                        </DropdownMenuItem>
                    }
                />
                <DropdownMenuSeparator />
                <ConfirmButton
                    trigger={
                        <DropdownMenuItem variant="destructive" onSelect={keepOpen}>
                            <Trash2 /> Delete folder
                        </DropdownMenuItem>
                    }
                    title={`Delete “${folder.name}”?`}
                    description={deleteFolderDescription(folderContents(tree, folder.id))}
                    action="Delete folder"
                    onConfirm={() => router.delete(`/folders/${folder.id}`, { preserveScroll: true })}
                />
            </DropdownMenuContent>
        </DropdownMenu>
    );
}
