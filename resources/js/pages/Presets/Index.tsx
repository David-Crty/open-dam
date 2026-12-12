import { router, useForm, usePage } from '@inertiajs/react';
import { MoreVertical, Pencil, Plus, SlidersHorizontal, Trash2 } from 'lucide-react';
import { type FormEvent, useState } from 'react';

import AssetThumbnail from '@/components/asset-thumbnail';
import { Code } from '@/components/code';
import ConfirmButton from '@/components/confirm-button';
import EmptyState from '@/components/empty-state';
import InputError from '@/components/input-error';
import PageHeader from '@/components/page-header';
import SearchInput from '@/components/search-input';
import { PaginationFooter } from '@/components/pagination';
import TransformationEditor from '@/components/transformation-editor';
import TransformationPreview from '@/components/transformation-preview';
import { Button } from '@/components/ui/button';
import { Card } from '@/components/ui/card';
import {
    Dialog,
    DialogClose,
    DialogContent,
    DialogDescription,
    DialogFooter,
    DialogHeader,
    DialogTitle,
} from '@/components/ui/dialog';
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuItem,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { useSearchParam } from '@/hooks/use-search-param';
import { useTransformationUrl } from '@/hooks/use-transformation-url';
import AppLayout from '@/layouts/app-layout';
import { type Step, toTransformationString } from '@/lib/transformations';
import { cn } from '@/lib/utils';
import type { Asset, Paginated, Preset, SharedProps } from '@/types';

type EditablePreset = Preset & { steps: Step[] };

export interface Props {
    presets: Paginated<EditablePreset>;
    filters: { q: string | null };
    samples: Asset[];
}

export default function PresetsIndex({ presets, filters, samples }: Props) {
    const canEdit = usePage<SharedProps>().props.auth?.can.manage_presets ?? false;
    const [sample, setSample] = useState(samples[0]);
    const [editing, setEditing] = useState<EditablePreset | 'new' | null>(null);
    const [search, setSearch] = useSearchParam(filters.q ?? '', (q) =>
        router.get('/presets', q ? { q } : {}, { preserveState: true, preserveScroll: true, replace: true }),
    );
    const empty = presets.total === 0 && !filters.q;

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
                    <>
                        {sample && samples.length > 1 && !empty && (
                            <SampleSelect samples={samples} value={sample} onChange={setSample} />
                        )}
                        {canEdit && (
                            <Button onClick={() => setEditing('new')}>
                                <Plus /> New preset
                            </Button>
                        )}
                    </>
                }
            />

            {empty ? (
                <EmptyState icon={SlidersHorizontal}>
                    No presets yet. Create one for each image size your sites use.
                </EmptyState>
            ) : (
                <div className="flex flex-col gap-4">
                    <SearchInput
                        aria-label="Search presets"
                        placeholder="Search names, descriptions, and parameters"
                        className="w-full sm:w-80"
                        value={search}
                        onChange={(event) => setSearch(event.target.value)}
                    />
                    {presets.total === 0 ? (
                        <EmptyState className="p-8">No preset matches “{filters.q}”.</EmptyState>
                    ) : (
                        <>
                            <div className="grid gap-4 sm:grid-cols-2 xl:grid-cols-3">
                                {presets.data.map((preset) => (
                                    <PresetCard
                                        key={preset.id}
                                        preset={preset}
                                        sample={sample}
                                        onEdit={canEdit ? () => setEditing(preset) : undefined}
                                    />
                                ))}
                            </div>
                            <PaginationFooter page={presets} />
                        </>
                    )}
                </div>
            )}

            {editing && (
                <PresetDialog
                    key={editing === 'new' ? 'new' : editing.id}
                    preset={editing === 'new' ? undefined : editing}
                    samples={samples}
                    sample={sample}
                    onSampleChange={setSample}
                    onClose={() => setEditing(null)}
                />
            )}
        </AppLayout>
    );
}

function PresetCard({ preset, sample, onEdit }: { preset: EditablePreset; sample?: Asset; onEdit?: () => void }) {
    const [deleting, setDeleting] = useState(false);
    const preview = sample && <PresetPreview sample={sample} transformation={`t_${preset.name}`} />;

    return (
        <Card className="gap-3 p-4">
            <div className="flex items-start gap-2">
                <div className="flex min-w-0 flex-1 flex-col gap-0.5">
                    <h2 className="truncate font-mono text-sm font-medium">t_{preset.name}</h2>
                    <p className="truncate text-xs text-muted-foreground">{preset.description || 'No description'}</p>
                </div>
                {onEdit && (
                    <>
                        <DropdownMenu modal={false}>
                            <DropdownMenuTrigger asChild>
                                <Button
                                    variant="ghost"
                                    size="icon-sm"
                                    aria-label={`More actions for t_${preset.name}`}
                                    className="-mt-1 -mr-1 shrink-0 text-muted-foreground"
                                >
                                    <MoreVertical />
                                </Button>
                            </DropdownMenuTrigger>
                            <DropdownMenuContent align="end">
                                <DropdownMenuItem onSelect={onEdit}>
                                    <Pencil /> Edit
                                </DropdownMenuItem>
                                <DropdownMenuItem variant="destructive" onSelect={() => setDeleting(true)}>
                                    <Trash2 /> Delete
                                </DropdownMenuItem>
                            </DropdownMenuContent>
                        </DropdownMenu>
                        <ConfirmButton
                            open={deleting}
                            onOpenChange={setDeleting}
                            title={`Delete t_${preset.name}?`}
                            description="URLs that use this preset will stop working."
                            action="Delete preset"
                            onConfirm={() => router.delete(`/presets/${preset.id}`)}
                        />
                    </>
                )}
            </div>
            {preview &&
                (onEdit ? (
                    <button
                        type="button"
                        aria-label={`Edit t_${preset.name}`}
                        onClick={onEdit}
                        className="rounded-lg text-left outline-none transition-shadow hover:shadow-lift focus-visible:ring-3 focus-visible:ring-ring/50"
                    >
                        {preview}
                    </button>
                ) : (
                    preview
                ))}
            <Code className="truncate font-mono text-muted-foreground">{preset.transformation}</Code>
        </Card>
    );
}

function PresetPreview({ sample, transformation }: { sample: Asset; transformation: string }) {
    const preview = useTransformationUrl(`/assets/${sample.id}/urls`, { transformation });

    return <TransformationPreview {...preview} compact />;
}

function SampleSelect({
    samples,
    value,
    onChange,
}: {
    samples: Asset[];
    value: Asset;
    onChange: (sample: Asset) => void;
}) {
    return (
        <Select
            value={value.id.toString()}
            onValueChange={(id) => onChange(samples.find((sample) => sample.id.toString() === id)!)}
        >
            <SelectTrigger aria-label="Preview on" className="w-56">
                <span className="text-muted-foreground">Preview on</span>
                <SelectValue />
            </SelectTrigger>
            <SelectContent>
                {samples.map((sample) => (
                    <SelectItem key={sample.id} value={sample.id.toString()}>
                        <span aria-hidden className="size-5 shrink-0 overflow-hidden rounded-sm">
                            <AssetThumbnail asset={sample} />
                        </span>
                        <span className="truncate">{sample.title}</span>
                    </SelectItem>
                ))}
            </SelectContent>
        </Select>
    );
}

function SampleStrip({
    samples,
    value,
    onChange,
}: {
    samples: Asset[];
    value: Asset;
    onChange: (sample: Asset) => void;
}) {
    return (
        <div role="group" aria-label="Preview on" className="flex flex-wrap gap-1.5">
            {samples.map((sample) => (
                <button
                    key={sample.id}
                    type="button"
                    title={sample.title}
                    aria-label={`Preview on ${sample.title}`}
                    aria-pressed={sample.id === value.id}
                    onClick={() => onChange(sample)}
                    className={cn(
                        'size-10 overflow-hidden rounded-md border outline-none transition-shadow focus-visible:ring-3 focus-visible:ring-ring/50',
                        sample.id === value.id
                            ? 'border-primary ring-2 ring-primary/40'
                            : 'opacity-70 hover:opacity-100',
                    )}
                >
                    <AssetThumbnail asset={sample} />
                </button>
            ))}
        </div>
    );
}

function PresetDialog({
    preset,
    samples,
    sample,
    onSampleChange,
    onClose,
}: {
    preset?: EditablePreset;
    samples: Asset[];
    sample?: Asset;
    onSampleChange: (sample: Asset) => void;
    onClose: () => void;
}) {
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
        if (preset) form.put(`/presets/${preset.id}`, { onSuccess: onClose });
        else form.post('/presets', { onSuccess: onClose });
    }

    return (
        <Dialog open onOpenChange={(open) => !open && onClose()}>
            <DialogContent className="max-h-[90vh] overflow-y-auto sm:max-w-5xl">
                <form onSubmit={submit} className="flex flex-col gap-5">
                    <DialogHeader>
                        <DialogTitle>{preset ? `Edit t_${preset.name}` : 'New preset'}</DialogTitle>
                        <DialogDescription>
                            A preset names a transformation, so URLs stay short and keep working without a signature.
                        </DialogDescription>
                    </DialogHeader>
                    <div className="grid items-start gap-6 lg:grid-cols-[minmax(0,1.3fr)_minmax(0,1fr)]">
                        <div className="flex min-w-0 flex-col gap-5">
                            <div className="grid gap-4 sm:grid-cols-2">
                                <div className="flex flex-col gap-2">
                                    <Label htmlFor="preset-name">Name</Label>
                                    <div className="relative">
                                        <span className="pointer-events-none absolute inset-y-0 left-2.5 flex items-center font-mono text-sm text-muted-foreground">
                                            t_
                                        </span>
                                        <Input
                                            id="preset-name"
                                            className="pl-7 font-mono"
                                            placeholder="card_thumbnail"
                                            value={form.data.name}
                                            aria-invalid={form.errors.name !== undefined}
                                            onChange={(e) => form.setData('name', e.target.value.toLowerCase())}
                                        />
                                    </div>
                                    <InputError message={form.errors.name} />
                                </div>
                                <div className="flex flex-col gap-2">
                                    <Label htmlFor="preset-description">Description</Label>
                                    <Input
                                        id="preset-description"
                                        placeholder="Optional"
                                        value={form.data.description}
                                        onChange={(e) => form.setData('description', e.target.value)}
                                    />
                                </div>
                            </div>
                            <TransformationEditor
                                value={steps}
                                onChange={changeSteps}
                                error={form.errors.transformation}
                            />
                        </div>
                        <div className="flex min-w-0 flex-col gap-3 lg:sticky lg:top-0">
                            {sample ? (
                                <>
                                    {form.data.transformation ? (
                                        <PresetPreview sample={sample} transformation={form.data.transformation} />
                                    ) : (
                                        <EmptyState className="aspect-video p-6">No parameters yet</EmptyState>
                                    )}
                                    <Code className="truncate font-mono">
                                        {form.data.transformation || 'No parameters yet'}
                                    </Code>
                                    <p className="truncate font-mono text-xs text-muted-foreground">
                                        /media/
                                        <span className="text-foreground">t_{form.data.name || 'name'}</span>/
                                        {sample.public_id}.{sample.extension}
                                    </p>
                                    {samples.length > 1 && (
                                        <SampleStrip samples={samples} value={sample} onChange={onSampleChange} />
                                    )}
                                </>
                            ) : (
                                <EmptyState className="aspect-video p-6">
                                    Upload an image to the library to preview presets.
                                </EmptyState>
                            )}
                        </div>
                    </div>
                    <DialogFooter>
                        <DialogClose asChild>
                            <Button type="button" variant="outline">
                                Cancel
                            </Button>
                        </DialogClose>
                        <Button type="submit" disabled={form.processing}>
                            {preset ? 'Save preset' : 'Create preset'}
                        </Button>
                    </DialogFooter>
                </form>
            </DialogContent>
        </Dialog>
    );
}
