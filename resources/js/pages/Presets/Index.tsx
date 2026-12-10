import { router, useForm, usePage } from '@inertiajs/react';
import { Pencil, Plus, Trash2 } from 'lucide-react';
import { type FormEvent, useEffect, useState } from 'react';

import ConfirmButton from '@/components/confirm-button';
import InputError from '@/components/input-error';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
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
import AppLayout from '@/layouts/app-layout';
import { postJson } from '@/lib/http';
import type { Asset, Preset, SharedProps } from '@/types';

export interface Props {
    presets: Preset[];
    samples: Asset[];
}

export default function PresetsIndex({ presets, samples }: Props) {
    const canEdit = usePage<SharedProps>().props.auth?.can.manage_presets ?? false;
    const sample = samples[0];

    return (
        <AppLayout header={<h1 className="text-sm font-medium">Presets</h1>}>
            <div className="flex flex-wrap items-start gap-3">
                <div className="min-w-0 flex-1">
                    <h1 className="text-xl font-semibold">Presets</h1>
                    <p className="text-sm text-muted-foreground">
                        Named transformations, delivered as <code className="text-xs">/media/t_name/id.jpg</code>. They
                        work without a signature even when ad-hoc transformations need one.
                    </p>
                </div>
                {canEdit && (
                    <PresetDialog
                        sample={sample}
                        trigger={
                            <Button>
                                <Plus /> New preset
                            </Button>
                        }
                    />
                )}
            </div>

            {presets.length === 0 ? (
                <div className="rounded-xl border border-dashed p-12 text-center text-sm text-muted-foreground">
                    No presets yet. Create one for each image size your sites use.
                </div>
            ) : (
                <div className="grid gap-4 sm:grid-cols-2 xl:grid-cols-3">
                    {presets.map((preset) => (
                        <Card key={preset.id}>
                            <CardHeader>
                                <CardTitle className="font-mono text-base">t_{preset.name}</CardTitle>
                                <CardDescription>{preset.description ?? 'No description'}</CardDescription>
                            </CardHeader>
                            <CardContent className="flex flex-col gap-3">
                                {sample && <PresetPreview sample={sample} transformation={`t_${preset.name}`} />}
                                <code className="truncate rounded bg-muted px-2 py-1 text-xs">
                                    {preset.transformation}
                                </code>
                                {canEdit && (
                                    <div className="flex gap-2">
                                        <PresetDialog
                                            preset={preset}
                                            sample={sample}
                                            trigger={
                                                <Button variant="outline" size="sm">
                                                    <Pencil /> Edit
                                                </Button>
                                            }
                                        />
                                        <ConfirmButton
                                            trigger={
                                                <Button variant="ghost" size="sm">
                                                    <Trash2 /> Delete
                                                </Button>
                                            }
                                            title={`Delete t_${preset.name}?`}
                                            description="URLs that use this preset will stop working."
                                            action="Delete preset"
                                            onConfirm={() => router.delete(`/presets/${preset.id}`)}
                                        />
                                    </div>
                                )}
                            </CardContent>
                        </Card>
                    ))}
                </div>
            )}
        </AppLayout>
    );
}

function PresetPreview({ sample, transformation }: { sample: Asset; transformation: string }) {
    const [url, setUrl] = useState<string | null>(null);
    const [error, setError] = useState<string | null>(null);

    useEffect(() => {
        const timer = setTimeout(() => {
            postJson<{ url: string }>(`/assets/${sample.id}/urls`, { transformation })
                .then((result) => (setUrl(result.url), setError(null)))
                .catch((failure: Error) => setError(failure.message));
        }, 300);
        return () => clearTimeout(timer);
    }, [sample.id, transformation]);

    return (
        <div className="flex aspect-video items-center justify-center overflow-hidden rounded-lg bg-muted">
            {error ? (
                <p className="p-2 text-xs text-destructive">{error}</p>
            ) : (
                url && <img src={url} alt="" className="max-h-full max-w-full object-contain" />
            )}
        </div>
    );
}

function PresetDialog({ preset, sample, trigger }: { preset?: Preset; sample?: Asset; trigger: React.ReactNode }) {
    const [open, setOpen] = useState(false);
    const form = useForm({
        name: preset?.name ?? '',
        transformation: preset?.transformation ?? 'c_fill,w_400,h_400',
        description: preset?.description ?? '',
    });

    function submit(event: FormEvent) {
        event.preventDefault();
        const options = { onSuccess: () => setOpen(false) };
        if (preset) form.put(`/presets/${preset.id}`, options);
        else form.post('/presets', { onSuccess: () => (setOpen(false), form.reset()) });
    }

    return (
        <Dialog open={open} onOpenChange={setOpen}>
            <DialogTrigger asChild>{trigger}</DialogTrigger>
            <DialogContent className="sm:max-w-xl">
                <form onSubmit={submit} className="flex flex-col gap-4">
                    <DialogHeader>
                        <DialogTitle>{preset ? 'Edit preset' : 'New preset'}</DialogTitle>
                        <DialogDescription>
                            Combine parameters such as <code>w_</code>, <code>h_</code>, <code>c_fill</code>,{' '}
                            <code>g_north</code>, <code>e_grayscale</code>, <code>q_80</code>, and <code>f_webp</code>.
                        </DialogDescription>
                    </DialogHeader>
                    <div className="flex flex-col gap-2">
                        <Label htmlFor="preset-name">Name</Label>
                        <Input
                            id="preset-name"
                            placeholder="card_thumbnail"
                            value={form.data.name}
                            onChange={(e) => form.setData('name', e.target.value.toLowerCase())}
                        />
                        <InputError message={form.errors.name} />
                    </div>
                    <div className="flex flex-col gap-2">
                        <Label htmlFor="preset-transformation">Transformation</Label>
                        <Input
                            id="preset-transformation"
                            className="font-mono"
                            value={form.data.transformation}
                            onChange={(e) => form.setData('transformation', e.target.value)}
                        />
                        <InputError message={form.errors.transformation} />
                    </div>
                    <div className="flex flex-col gap-2">
                        <Label htmlFor="preset-description">Description</Label>
                        <Input
                            id="preset-description"
                            value={form.data.description}
                            onChange={(e) => form.setData('description', e.target.value)}
                        />
                    </div>
                    {sample && form.data.transformation && (
                        <PresetPreview sample={sample} transformation={form.data.transformation} />
                    )}
                    <DialogFooter>
                        <Button type="submit" disabled={form.processing}>
                            {preset ? 'Save preset' : 'Create preset'}
                        </Button>
                    </DialogFooter>
                </form>
            </DialogContent>
        </Dialog>
    );
}
