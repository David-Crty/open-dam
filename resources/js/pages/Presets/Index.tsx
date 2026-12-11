import { router, useForm, usePage } from '@inertiajs/react';
import { Pencil, Plus, SlidersHorizontal, Trash2 } from 'lucide-react';
import { type FormEvent, useState } from 'react';

import { Code } from '@/components/code';
import EmptyState from '@/components/empty-state';
import PageHeader from '@/components/page-header';
import ConfirmButton from '@/components/confirm-button';
import InputError from '@/components/input-error';
import TransformationEditor from '@/components/transformation-editor';
import TransformationPreview from '@/components/transformation-preview';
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
import { useTransformationUrl } from '@/hooks/use-transformation-url';
import AppLayout from '@/layouts/app-layout';
import { type Step, toTransformationString } from '@/lib/transformations';
import type { Asset, Preset, SharedProps } from '@/types';

type EditablePreset = Preset & { steps: Step[] };

export interface Props {
    presets: EditablePreset[];
    samples: Asset[];
}

export default function PresetsIndex({ presets, samples }: Props) {
    const canEdit = usePage<SharedProps>().props.auth?.can.manage_presets ?? false;
    const sample = samples[0];

    return (
        <AppLayout title="Presets">
            <PageHeader
                title="Presets"
                description={
                    <>
                        Named transformations, delivered as <Code>/media/t_name/id.jpg</Code>. They work without a
                        signature even when ad-hoc transformations need one.
                    </>
                }
                actions={
                    canEdit && (
                        <PresetDialog
                            sample={sample}
                            trigger={
                                <Button>
                                    <Plus /> New preset
                                </Button>
                            }
                        />
                    )
                }
            />

            {presets.length === 0 ? (
                <EmptyState icon={SlidersHorizontal}>
                    No presets yet. Create one for each image size your sites use.
                </EmptyState>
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
                                <Code className="truncate px-2 py-1">{preset.transformation}</Code>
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
    const preview = useTransformationUrl(`/assets/${sample.id}/urls`, { transformation });

    return <TransformationPreview {...preview} compact />;
}

function PresetDialog({
    preset,
    sample,
    trigger,
}: {
    preset?: EditablePreset;
    sample?: Asset;
    trigger: React.ReactNode;
}) {
    const [open, setOpen] = useState(false);
    const initialSteps: Step[] = preset?.steps ?? [{ crop: 'fill', width: 400, height: 400 }];
    const [steps, setSteps] = useState<Step[]>(initialSteps);
    const form = useForm({
        name: preset?.name ?? '',
        transformation: toTransformationString(initialSteps),
        description: preset?.description ?? '',
    });

    function changeSteps(next: Step[]) {
        setSteps(next);
        form.setData('transformation', toTransformationString(next));
    }

    function submit(event: FormEvent) {
        event.preventDefault();
        const options = { onSuccess: () => setOpen(false) };
        if (preset) form.put(`/presets/${preset.id}`, options);
        else form.post('/presets', { onSuccess: () => (setOpen(false), form.reset(), setSteps(initialSteps)) });
    }

    return (
        <Dialog open={open} onOpenChange={setOpen}>
            <DialogTrigger asChild>{trigger}</DialogTrigger>
            <DialogContent className="max-h-[90vh] overflow-y-auto sm:max-w-4xl">
                <form onSubmit={submit} className="flex flex-col gap-4">
                    <DialogHeader>
                        <DialogTitle>{preset ? 'Edit preset' : 'New preset'}</DialogTitle>
                        <DialogDescription>
                            A preset names a transformation, so URLs stay short and keep working without a signature.
                        </DialogDescription>
                    </DialogHeader>
                    <div className="grid gap-4 sm:grid-cols-2">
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
                            <Label htmlFor="preset-description">Description</Label>
                            <Input
                                id="preset-description"
                                value={form.data.description}
                                onChange={(e) => form.setData('description', e.target.value)}
                            />
                        </div>
                    </div>
                    <div className="grid gap-6 lg:grid-cols-[minmax(0,1.4fr)_minmax(0,1fr)]">
                        <TransformationEditor value={steps} onChange={changeSteps} error={form.errors.transformation} />
                        <div className="flex flex-col gap-2 lg:sticky lg:top-0 lg:self-start">
                            <Code className="truncate px-2 py-1">
                                {form.data.transformation || 'No parameters yet'}
                            </Code>
                            {sample && form.data.transformation && (
                                <PresetPreview sample={sample} transformation={form.data.transformation} />
                            )}
                        </div>
                    </div>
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
