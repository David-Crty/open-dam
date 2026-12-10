import { type ReactNode, useState } from 'react';

import FolderSelect from '@/components/folder-select';
import { Button } from '@/components/ui/button';
import {
    Dialog,
    DialogContent,
    DialogDescription,
    DialogFooter,
    DialogHeader,
    DialogTitle,
    DialogTrigger,
} from '@/components/ui/dialog';
import type { Folder } from '@/types';

/** Asks which folder to move assets into; `null` is the library root. */
export default function MoveDialog({
    title,
    tree,
    initialFolderId = null,
    trigger,
    onMove,
}: {
    title: string;
    tree: Folder[];
    initialFolderId?: number | null;
    trigger: ReactNode;
    onMove: (folderId: number | null) => void;
}) {
    const [open, setOpen] = useState(false);
    const [target, setTarget] = useState<number | null>(initialFolderId);

    return (
        <Dialog open={open} onOpenChange={setOpen}>
            <DialogTrigger asChild>{trigger}</DialogTrigger>
            <DialogContent>
                <DialogHeader>
                    <DialogTitle>{title}</DialogTitle>
                    <DialogDescription>Assets follow the visibility of the folder they move to.</DialogDescription>
                </DialogHeader>
                <FolderSelect folders={tree} value={target} onChange={setTarget} />
                <DialogFooter>
                    <Button
                        onClick={() => {
                            onMove(target);
                            setOpen(false);
                        }}
                    >
                        Move
                    </Button>
                </DialogFooter>
            </DialogContent>
        </Dialog>
    );
}
