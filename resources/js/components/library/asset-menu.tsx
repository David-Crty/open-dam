import { Link, useForm, usePage } from '@inertiajs/react';
import { Download, ExternalLink, FolderInput, Link2, MoreVertical, Pencil, Share2, Trash2 } from 'lucide-react';
import { type FormEvent, useState } from 'react';
import { toast } from 'sonner';

import ConfirmButton from '@/components/confirm-button';
import InputError from '@/components/input-error';
import type { MoveAssets } from '@/components/library/asset-drag';
import MoveDialog from '@/components/library/move-dialog';
import ShareDialog from '@/components/share-dialog';
import { Button } from '@/components/ui/button';
import { Dialog, DialogContent, DialogFooter, DialogHeader, DialogTitle } from '@/components/ui/dialog';
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuItem,
    DropdownMenuSeparator,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { Input } from '@/components/ui/input';
import { cn } from '@/lib/utils';
import type { Asset, Folder, SharedProps } from '@/types';

type AssetDialog = 'rename' | 'share' | 'move' | 'trash';

/** The ⋮ menu of one asset in the library, with what the viewer may do to it. */
export default function AssetMenu({
    asset,
    tree,
    onMove,
    onTrash,
    className,
}: {
    asset: Asset;
    tree: Folder[];
    onMove?: MoveAssets;
    onTrash?: (ids: number[]) => void;
    className?: string;
}) {
    const can = usePage<SharedProps>().props.auth?.can;
    // The dialogs sit beside the menu, not in it, so choosing an item can close the menu.
    const [dialog, setDialog] = useState<AssetDialog | null>(null);
    const opens = (name: AssetDialog) => ({
        open: dialog === name,
        onOpenChange: (open: boolean) => setDialog(open ? name : null),
    });

    async function copyLink() {
        await navigator.clipboard.writeText(asset.urls.original);
        toast.success('Link copied.');
    }

    return (
        <>
            <DropdownMenu modal={false}>
                <DropdownMenuTrigger asChild>
                    <Button
                        variant="ghost"
                        size="icon-sm"
                        aria-label={`More actions for ${asset.title}`}
                        title="More actions"
                        className={cn('shrink-0 text-muted-foreground', className)}
                    >
                        <MoreVertical />
                    </Button>
                </DropdownMenuTrigger>
                <DropdownMenuContent align="end" className="min-w-48">
                    <DropdownMenuItem asChild>
                        <Link href={`/assets/${asset.id}`}>
                            <ExternalLink /> Open
                        </Link>
                    </DropdownMenuItem>
                    <DropdownMenuItem asChild>
                        <a href={asset.urls.original} download={asset.filename}>
                            <Download /> Download
                        </a>
                    </DropdownMenuItem>
                    <DropdownMenuItem onSelect={() => void copyLink()}>
                        <Link2 /> Copy link
                    </DropdownMenuItem>
                    {(can?.edit_assets || can?.share_assets) && <DropdownMenuSeparator />}
                    {can?.edit_assets && (
                        <DropdownMenuItem onSelect={() => setDialog('rename')}>
                            <Pencil /> Rename
                        </DropdownMenuItem>
                    )}
                    {can?.share_assets && (
                        <DropdownMenuItem onSelect={() => setDialog('share')}>
                            <Share2 /> Share
                        </DropdownMenuItem>
                    )}
                    {onMove && (
                        <DropdownMenuItem onSelect={() => setDialog('move')}>
                            <FolderInput /> Move
                        </DropdownMenuItem>
                    )}
                    {onTrash && (
                        <>
                            <DropdownMenuSeparator />
                            <DropdownMenuItem variant="destructive" onSelect={() => setDialog('trash')}>
                                <Trash2 /> Move to trash
                            </DropdownMenuItem>
                        </>
                    )}
                </DropdownMenuContent>
            </DropdownMenu>

            {can?.edit_assets && <RenameDialog asset={asset} {...opens('rename')} />}
            {can?.share_assets && (
                <ShareDialog target={{ asset_id: asset.id }} defaultName={asset.title} {...opens('share')} />
            )}
            {onMove && (
                <MoveDialog
                    title={`Move “${asset.title}”`}
                    tree={tree}
                    initialFolderId={asset.folder_id}
                    onMove={(folderId) => onMove([asset.id], folderId)}
                    {...opens('move')}
                />
            )}
            {onTrash && (
                <ConfirmButton
                    title={`Move “${asset.title}” to the trash?`}
                    description="Its URLs stop working right away. You can restore it from the trash."
                    action="Move to trash"
                    onConfirm={() => onTrash([asset.id])}
                    {...opens('trash')}
                />
            )}
        </>
    );
}

function RenameDialog({
    asset,
    open,
    onOpenChange,
}: {
    asset: Asset;
    open: boolean;
    onOpenChange: (open: boolean) => void;
}) {
    const form = useForm({ title: asset.title });

    function submit(event: FormEvent) {
        event.preventDefault();
        form.patch(`/assets/${asset.id}`, { preserveScroll: true, onSuccess: () => onOpenChange(false) });
    }

    return (
        <Dialog open={open} onOpenChange={onOpenChange}>
            <DialogContent>
                <form onSubmit={submit} className="flex flex-col gap-4">
                    <DialogHeader>
                        <DialogTitle>Rename</DialogTitle>
                    </DialogHeader>
                    <div className="flex flex-col gap-2">
                        <Input
                            aria-label="Title"
                            autoFocus
                            value={form.data.title}
                            onChange={(event) => form.setData('title', event.target.value)}
                        />
                        <InputError message={form.errors.title} />
                    </div>
                    <DialogFooter>
                        <Button type="submit" disabled={form.processing}>
                            Rename
                        </Button>
                    </DialogFooter>
                </form>
            </DialogContent>
        </Dialog>
    );
}
