import { Link, useForm, usePage } from '@inertiajs/react';
import { Download, ExternalLink, FolderInput, Link2, MoreVertical, Pencil, Share2, Trash2 } from 'lucide-react';
import { type FormEvent, type ReactNode, useState } from 'react';
import { toast } from 'sonner';

import ConfirmButton from '@/components/confirm-button';
import InputError from '@/components/input-error';
import MoveDialog from '@/components/library/move-dialog';
import ShareDialog from '@/components/share-dialog';
import { Button } from '@/components/ui/button';
import { Dialog, DialogContent, DialogFooter, DialogHeader, DialogTitle, DialogTrigger } from '@/components/ui/dialog';
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuItem,
    DropdownMenuSeparator,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { Input } from '@/components/ui/input';
import type { MoveAssets } from '@/hooks/use-asset-drag';
import { cn } from '@/lib/utils';
import type { Asset, Folder, SharedProps } from '@/types';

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
    const keepOpen = (event: Event) => event.preventDefault();

    async function copyLink() {
        await navigator.clipboard.writeText(asset.urls.original);
        toast.success('Link copied.');
    }

    return (
        <DropdownMenu>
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
                    <RenameDialog
                        asset={asset}
                        trigger={
                            <DropdownMenuItem onSelect={keepOpen}>
                                <Pencil /> Rename
                            </DropdownMenuItem>
                        }
                    />
                )}
                {can?.share_assets && (
                    <ShareDialog
                        target={{ asset_id: asset.id }}
                        defaultName={asset.title}
                        trigger={
                            <DropdownMenuItem onSelect={keepOpen}>
                                <Share2 /> Share
                            </DropdownMenuItem>
                        }
                    />
                )}
                {onMove && (
                    <MoveDialog
                        title={`Move “${asset.title}”`}
                        tree={tree}
                        initialFolderId={asset.folder_id}
                        onMove={(folderId) => onMove([asset.id], folderId)}
                        trigger={
                            <DropdownMenuItem onSelect={keepOpen}>
                                <FolderInput /> Move
                            </DropdownMenuItem>
                        }
                    />
                )}
                {onTrash && (
                    <>
                        <DropdownMenuSeparator />
                        <ConfirmButton
                            trigger={
                                <DropdownMenuItem variant="destructive" onSelect={keepOpen}>
                                    <Trash2 /> Move to trash
                                </DropdownMenuItem>
                            }
                            title={`Move “${asset.title}” to the trash?`}
                            description="Its URLs stop working right away. You can restore it from the trash."
                            action="Move to trash"
                            onConfirm={() => onTrash([asset.id])}
                        />
                    </>
                )}
            </DropdownMenuContent>
        </DropdownMenu>
    );
}

function RenameDialog({ asset, trigger }: { asset: Asset; trigger: ReactNode }) {
    const [open, setOpen] = useState(false);
    const form = useForm({ title: asset.title });

    function submit(event: FormEvent) {
        event.preventDefault();
        form.patch(`/assets/${asset.id}`, { preserveScroll: true, onSuccess: () => setOpen(false) });
    }

    return (
        <Dialog open={open} onOpenChange={setOpen}>
            <DialogTrigger asChild>{trigger}</DialogTrigger>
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
