import { Link, router } from '@inertiajs/react';
import { ExternalLink, Pencil, Share2, Trash2 } from 'lucide-react';
import { type ReactNode, useState } from 'react';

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
import type { Folder } from '@/types';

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
    trigger,
    withOpen = false,
    align = 'end',
}: {
    folder: Folder;
    tree: Folder[];
    trigger: ReactNode;
    withOpen?: boolean;
    align?: 'start' | 'end';
}) {
    // The dialogs sit beside the menu, not in it, so choosing an item can close the menu.
    const [dialog, setDialog] = useState<'edit' | 'share' | 'delete' | null>(null);
    const opens = (name: 'edit' | 'share' | 'delete') => ({
        open: dialog === name,
        onOpenChange: (open: boolean) => setDialog(open ? name : null),
    });

    return (
        <>
            <DropdownMenu modal={false}>
                <DropdownMenuTrigger asChild>{trigger}</DropdownMenuTrigger>
                <DropdownMenuContent align={align} className="min-w-44">
                    {withOpen && (
                        <DropdownMenuItem asChild>
                            <Link href={`/library?folder=${folder.id}`}>
                                <ExternalLink /> Open
                            </Link>
                        </DropdownMenuItem>
                    )}
                    <DropdownMenuItem onSelect={() => setDialog('edit')}>
                        <Pencil /> Edit folder
                    </DropdownMenuItem>
                    <DropdownMenuItem onSelect={() => setDialog('share')}>
                        <Share2 /> Share folder
                    </DropdownMenuItem>
                    <DropdownMenuSeparator />
                    <DropdownMenuItem variant="destructive" onSelect={() => setDialog('delete')}>
                        <Trash2 /> Delete folder
                    </DropdownMenuItem>
                </DropdownMenuContent>
            </DropdownMenu>

            <FolderDialog folder={folder} {...opens('edit')} />
            <ShareDialog target={{ folder_id: folder.id }} defaultName={folder.name} {...opens('share')} />
            <ConfirmButton
                title={`Delete “${folder.name}”?`}
                description={deleteFolderDescription(folderContents(tree, folder.id))}
                action="Delete folder"
                onConfirm={() => router.delete(`/folders/${folder.id}`, { preserveScroll: true })}
                {...opens('delete')}
            />
        </>
    );
}
