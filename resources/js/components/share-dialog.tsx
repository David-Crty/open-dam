import { useForm } from '@inertiajs/react';
import { type FormEvent, type ReactNode, useState } from 'react';

import { CopyField } from '@/components/copy-button';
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
import { Switch } from '@/components/ui/switch';
import { useDialogOpen } from '@/hooks/use-dialog-open';

/** Creates a public link to one asset or one folder, then shows it to copy. */
export default function ShareDialog({
    trigger,
    open: openProp,
    onOpenChange,
    target,
    defaultName,
}: {
    trigger?: ReactNode;
    open?: boolean;
    onOpenChange?: (open: boolean) => void;
    target: { asset_id: number } | { folder_id: number };
    defaultName: string;
}) {
    const [open, setOpen] = useDialogOpen(openProp, onOpenChange);
    const [created, setCreated] = useState<string | null>(null);
    const form = useForm({
        name: defaultName,
        password: '',
        expires_on: '',
        allow_download: true,
        ...target,
    });

    function submit(event: FormEvent) {
        event.preventDefault();
        form.transform((data) => ({
            ...data,
            password: data.password || null,
            expires_on: data.expires_on || null,
        }));
        form.post('/share-links', {
            preserveScroll: true,
            onSuccess: (page) => {
                const url = (page.flash as Record<string, unknown> | undefined)?.share_url;
                setCreated(typeof url === 'string' ? url : null);
                form.reset('password', 'expires_on');
            },
        });
    }

    return (
        <Dialog
            open={open}
            onOpenChange={(next) => {
                setOpen(next);
                if (!next) setCreated(null);
            }}
        >
            {trigger && <DialogTrigger asChild>{trigger}</DialogTrigger>}
            <DialogContent>
                <DialogHeader>
                    <DialogTitle>Share link</DialogTitle>
                    <DialogDescription>
                        Anyone with the link can view, even private assets. Protect it with a password or an expiry
                        date.
                    </DialogDescription>
                </DialogHeader>
                {created ? (
                    <div className="flex flex-col gap-3">
                        <p className="text-sm">Your link is ready:</p>
                        <CopyField value={created} />
                        <DialogFooter>
                            <Button variant="outline" onClick={() => setCreated(null)}>
                                Create another
                            </Button>
                        </DialogFooter>
                    </div>
                ) : (
                    <form onSubmit={submit} className="flex flex-col gap-4">
                        <div className="flex flex-col gap-2">
                            <Label htmlFor="share-name">Name</Label>
                            <Input
                                id="share-name"
                                value={form.data.name}
                                onChange={(e) => form.setData('name', e.target.value)}
                            />
                            <InputError message={form.errors.name} />
                        </div>
                        <div className="grid grid-cols-2 gap-4">
                            <div className="flex flex-col gap-2">
                                <Label htmlFor="share-password">Password (optional)</Label>
                                <Input
                                    id="share-password"
                                    type="password"
                                    autoComplete="new-password"
                                    value={form.data.password}
                                    onChange={(e) => form.setData('password', e.target.value)}
                                />
                                <InputError message={form.errors.password} />
                            </div>
                            <div className="flex flex-col gap-2">
                                <Label htmlFor="share-expires">Expires after (optional)</Label>
                                <Input
                                    id="share-expires"
                                    type="date"
                                    value={form.data.expires_on}
                                    onChange={(e) => form.setData('expires_on', e.target.value)}
                                />
                                <InputError message={form.errors.expires_on} />
                            </div>
                        </div>
                        <div className="flex items-center gap-2">
                            <Switch
                                id="share-download"
                                checked={form.data.allow_download}
                                onCheckedChange={(checked) => form.setData('allow_download', checked)}
                            />
                            <Label htmlFor="share-download">Allow downloading originals</Label>
                        </div>
                        <DialogFooter>
                            <Button type="submit" disabled={form.processing}>
                                Create link
                            </Button>
                        </DialogFooter>
                    </form>
                )}
            </DialogContent>
        </Dialog>
    );
}
