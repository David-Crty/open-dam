import { useForm } from '@inertiajs/react';
import { type FormEvent, type ReactNode } from 'react';

import InputError from '@/components/input-error';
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
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { useDialogOpen } from '@/hooks/use-dialog-open';
import type { Folder, Visibility } from '@/types';

/** Creates a folder inside `parentId`, or renames `folder` and changes its visibility. */
export default function FolderDialog({
    trigger,
    open: openProp,
    onOpenChange,
    folder,
    parentId,
    defaultVisibility,
}: {
    trigger?: ReactNode;
    open?: boolean;
    onOpenChange?: (open: boolean) => void;
    folder?: Folder;
    parentId?: number | null;
    /** The visibility a new folder starts with; an edited folder keeps its own. */
    defaultVisibility?: Visibility;
}) {
    const [open, setOpen] = useDialogOpen(openProp, onOpenChange);
    const form = useForm({
        name: folder?.name ?? '',
        visibility: folder?.visibility ?? defaultVisibility ?? 'public',
        parent_id: folder ? folder.parent_id : (parentId ?? null),
    });

    function submit(event: FormEvent) {
        event.preventDefault();
        const options = { preserveScroll: true, onSuccess: () => setOpen(false) };
        if (folder) {
            form.patch(`/folders/${folder.id}`, options);
        } else {
            form.post('/folders', { ...options, onSuccess: () => (setOpen(false), form.reset()) });
        }
    }

    return (
        <Dialog open={open} onOpenChange={setOpen}>
            {trigger && <DialogTrigger asChild>{trigger}</DialogTrigger>}
            <DialogContent>
                <form onSubmit={submit} className="flex flex-col gap-4">
                    <DialogHeader>
                        <DialogTitle>{folder ? 'Edit folder' : 'New folder'}</DialogTitle>
                        <DialogDescription>
                            Private folders deliver their assets only through signed, expiring URLs.
                        </DialogDescription>
                    </DialogHeader>
                    <div className="flex flex-col gap-2">
                        <Label htmlFor="folder-name">Name</Label>
                        <Input
                            id="folder-name"
                            autoFocus
                            value={form.data.name}
                            onChange={(event) => form.setData('name', event.target.value)}
                        />
                        <InputError message={form.errors.name ?? form.errors.parent_id} />
                    </div>
                    <div className="flex flex-col gap-2">
                        <Label htmlFor="folder-visibility">Delivery</Label>
                        <Select
                            value={form.data.visibility}
                            onValueChange={(value) => form.setData('visibility', value as Visibility)}
                        >
                            <SelectTrigger id="folder-visibility" className="w-full">
                                <SelectValue />
                            </SelectTrigger>
                            <SelectContent>
                                <SelectItem value="public">Public — anyone with the URL</SelectItem>
                                <SelectItem value="private">Private — signed URLs only</SelectItem>
                            </SelectContent>
                        </Select>
                    </div>
                    <DialogFooter>
                        <Button type="submit" disabled={form.processing}>
                            {folder ? 'Save' : 'Create folder'}
                        </Button>
                    </DialogFooter>
                </form>
            </DialogContent>
        </Dialog>
    );
}
