import { Link, router, useForm, usePage } from '@inertiajs/react';
import { Download, ExternalLink, Lock, Share2, Trash2 } from 'lucide-react';
import { type FormEvent, useState } from 'react';

import AssetThumbnail from '@/components/asset-thumbnail';
import ConfirmButton from '@/components/confirm-button';
import { CopyField } from '@/components/copy-button';
import FolderSelect from '@/components/folder-select';
import InputError from '@/components/input-error';
import ShareDialog from '@/components/share-dialog';
import TransformationEditor from '@/components/transformation-editor';
import TransformationPreview from '@/components/transformation-preview';
import { Badge } from '@/components/ui/badge';
import {
    Breadcrumb,
    BreadcrumbItem,
    BreadcrumbLink,
    BreadcrumbList,
    BreadcrumbPage,
    BreadcrumbSeparator,
} from '@/components/ui/breadcrumb';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { Tabs, TabsContent, TabsList, TabsTrigger } from '@/components/ui/tabs';
import { Textarea } from '@/components/ui/textarea';
import { useTransformationUrl } from '@/hooks/use-transformation-url';
import AppLayout from '@/layouts/app-layout';
import { formatBytes, formatDate, formatDateTime } from '@/lib/format';
import { fixedFormat, type Step, toTransformationString } from '@/lib/transformations';
import type { Asset, Folder, SharedProps } from '@/types';

interface Share {
    id: number;
    name: string;
    url: string;
    expires_at: string | null;
    has_password: boolean;
    allow_download: boolean;
}

export interface Props {
    asset: Asset;
    metadata: { exif?: Record<string, string | number>; error?: string } | null;
    uploader: string | null;
    location: string;
    /** Where the original lives inside its storage location. */
    path: string;
    breadcrumbs: Folder[];
    shares: Share[];
    /** The names of the organization's presets. */
    presets: string[];
    tree: Folder[];
}

export default function AssetShow({
    asset,
    metadata,
    uploader,
    location,
    path,
    breadcrumbs,
    shares,
    presets,
    tree,
}: Props) {
    const { auth } = usePage<SharedProps>().props;
    const can = auth?.can;
    const canEdit = can?.edit_assets ?? false;

    return (
        <AppLayout header={<AssetBreadcrumbs breadcrumbs={breadcrumbs} title={asset.title} />}>
            <div className="flex flex-wrap items-start gap-3">
                <div className="min-w-0 flex-1">
                    <h1 className="truncate text-xl font-semibold">{asset.title}</h1>
                    <p className="text-sm text-muted-foreground">
                        {asset.filename} · {formatBytes(asset.size)}
                        {asset.width && asset.height ? ` · ${asset.width}×${asset.height}` : ''}
                    </p>
                </div>
                <Button variant="outline" asChild>
                    <a href={asset.urls.original} target="_blank" rel="noreferrer">
                        <ExternalLink /> Open
                    </a>
                </Button>
                <Button variant="outline" asChild>
                    <a href={asset.urls.original} download={asset.filename}>
                        <Download /> Download
                    </a>
                </Button>
                {can?.share_assets && (
                    <ShareDialog
                        target={{ asset_id: asset.id }}
                        defaultName={asset.title}
                        trigger={
                            <Button variant="outline">
                                <Share2 /> Share
                            </Button>
                        }
                    />
                )}
                {can?.delete_assets && (
                    <ConfirmButton
                        trigger={
                            <Button variant="destructive">
                                <Trash2 /> Trash
                            </Button>
                        }
                        title="Move this asset to the trash?"
                        description="Its URLs stop working right away. You can restore it from the trash."
                        action="Move to trash"
                        onConfirm={() => router.delete(`/assets/${asset.id}`)}
                    />
                )}
            </div>

            <div className="grid gap-6 xl:grid-cols-[minmax(0,1.6fr)_minmax(0,1fr)]">
                <div className="flex min-w-0 flex-col gap-6">
                    <div
                        className="flex max-h-[70vh] min-h-64 items-center justify-center overflow-hidden rounded-xl border"
                        style={{ backgroundColor: asset.dominant_color ?? undefined }}
                    >
                        {asset.urls.preview ? (
                            <img
                                src={asset.urls.preview}
                                alt={asset.alt_text ?? asset.title}
                                className="max-h-[70vh] max-w-full object-contain"
                            />
                        ) : asset.kind === 'video' ? (
                            <video src={asset.urls.original} controls className="max-h-[70vh] max-w-full" />
                        ) : asset.kind === 'audio' ? (
                            <audio src={asset.urls.original} controls className="w-full max-w-md" />
                        ) : (
                            <div className="size-48">
                                <AssetThumbnail asset={asset} className="rounded-xl" />
                            </div>
                        )}
                    </div>

                    <Tabs defaultValue={asset.transformable ? 'transform' : 'links'}>
                        <TabsList>
                            {asset.transformable && <TabsTrigger value="transform">Transform</TabsTrigger>}
                            <TabsTrigger value="links">Links</TabsTrigger>
                            <TabsTrigger value="metadata">Metadata</TabsTrigger>
                        </TabsList>
                        {asset.transformable && (
                            <TabsContent value="transform" className="pt-4">
                                <TransformTab asset={asset} presets={presets} />
                            </TabsContent>
                        )}
                        <TabsContent value="links" className="flex flex-col gap-4 pt-4">
                            <LinkRow label="Original" url={asset.urls.original} />
                            {asset.transformable &&
                                presets.map((preset) => (
                                    <LinkRow
                                        key={preset}
                                        label={`Preset: ${preset}`}
                                        url={asset.urls.original.replace(
                                            `/${asset.public_id}.`,
                                            `/t_${preset}/${asset.public_id}.`,
                                        )}
                                        hint={
                                            asset.visibility === 'private'
                                                ? 'Use the Transform tab for a signed URL.'
                                                : undefined
                                        }
                                    />
                                ))}
                            {shares.length > 0 && (
                                <div className="flex flex-col gap-2">
                                    <h3 className="text-sm font-medium">Share links</h3>
                                    {shares.map((share) => (
                                        <div key={share.id} className="flex flex-col gap-1">
                                            <p className="text-xs text-muted-foreground">
                                                {share.name}
                                                {share.has_password && ' · password'}
                                                {share.expires_at && ` · until ${formatDate(share.expires_at)}`}
                                            </p>
                                            <CopyField value={share.url} />
                                        </div>
                                    ))}
                                </div>
                            )}
                        </TabsContent>
                        <TabsContent value="metadata" className="pt-4">
                            <MetadataTable
                                asset={asset}
                                metadata={metadata}
                                uploader={uploader}
                                location={location}
                                path={path}
                            />
                        </TabsContent>
                    </Tabs>
                </div>

                <DetailsForm asset={asset} tree={tree} canEdit={canEdit} />
            </div>
        </AppLayout>
    );
}

function TransformTab({ asset, presets }: { asset: Asset; presets: string[] }) {
    const [steps, setSteps] = useState<Step[]>([{ crop: 'limit', width: 800, format: 'auto' }]);
    const transformation = toTransformationString(steps);
    const extension = fixedFormat(steps) ?? asset.extension;
    const preview = useTransformationUrl(`/assets/${asset.id}/urls`, { transformation, extension });

    return (
        <div className="grid gap-6 lg:grid-cols-[minmax(0,1.2fr)_minmax(0,1fr)]">
            <TransformationEditor value={steps} onChange={setSteps} presets={presets} />
            <div className="lg:sticky lg:top-4 lg:self-start">
                <TransformationPreview {...preview} />
            </div>
        </div>
    );
}

function AssetBreadcrumbs({ breadcrumbs, title }: { breadcrumbs: Folder[]; title: string }) {
    return (
        <Breadcrumb>
            <BreadcrumbList>
                <BreadcrumbItem>
                    <BreadcrumbLink asChild>
                        <Link href="/library">Library</Link>
                    </BreadcrumbLink>
                </BreadcrumbItem>
                {breadcrumbs.map((crumb) => (
                    <span key={crumb.id} className="contents">
                        <BreadcrumbSeparator />
                        <BreadcrumbItem>
                            <BreadcrumbLink asChild>
                                <Link href={`/library?folder=${crumb.id}`}>{crumb.name}</Link>
                            </BreadcrumbLink>
                        </BreadcrumbItem>
                    </span>
                ))}
                <BreadcrumbSeparator />
                <BreadcrumbItem>
                    <BreadcrumbPage className="max-w-48 truncate">{title}</BreadcrumbPage>
                </BreadcrumbItem>
            </BreadcrumbList>
        </Breadcrumb>
    );
}

function LinkRow({ label, url, hint }: { label: string; url: string; hint?: string }) {
    return (
        <div className="flex flex-col gap-1">
            <p className="text-xs text-muted-foreground">
                {label}
                {hint && <span> — {hint}</span>}
            </p>
            <CopyField value={url} />
        </div>
    );
}

function DetailsForm({ asset, tree, canEdit }: { asset: Asset; tree: Folder[]; canEdit: boolean }) {
    const form = useForm({
        title: asset.title,
        alt_text: asset.alt_text ?? '',
        description: asset.description ?? '',
        tags: asset.tags,
        folder_id: asset.folder_id,
    });
    const [tagInput, setTagInput] = useState('');

    function addTag() {
        const tag = tagInput.trim().toLowerCase();
        if (tag && !form.data.tags.includes(tag)) form.setData('tags', [...form.data.tags, tag]);
        setTagInput('');
    }

    function submit(event: FormEvent) {
        event.preventDefault();
        form.patch(`/assets/${asset.id}`, { preserveScroll: true });
    }

    return (
        <Card className="h-fit">
            <CardHeader>
                <CardTitle className="flex items-center gap-2">
                    Details
                    {asset.visibility === 'private' && (
                        <Badge variant="secondary">
                            <Lock /> Private
                        </Badge>
                    )}
                </CardTitle>
                <CardDescription>Uploaded {formatDateTime(asset.created_at)}</CardDescription>
            </CardHeader>
            <CardContent>
                <form onSubmit={submit} className="flex flex-col gap-4">
                    <fieldset disabled={!canEdit} className="flex flex-col gap-4">
                        <div className="flex flex-col gap-2">
                            <Label htmlFor="title">Title</Label>
                            <Input
                                id="title"
                                value={form.data.title}
                                onChange={(e) => form.setData('title', e.target.value)}
                            />
                            <InputError message={form.errors.title} />
                        </div>
                        <div className="flex flex-col gap-2">
                            <Label htmlFor="alt_text">Alt text</Label>
                            <Textarea
                                id="alt_text"
                                rows={2}
                                placeholder="Describe the image for people who can't see it"
                                value={form.data.alt_text}
                                onChange={(e) => form.setData('alt_text', e.target.value)}
                            />
                            <InputError message={form.errors.alt_text} />
                        </div>
                        <div className="flex flex-col gap-2">
                            <Label htmlFor="description">Description</Label>
                            <Textarea
                                id="description"
                                rows={3}
                                value={form.data.description}
                                onChange={(e) => form.setData('description', e.target.value)}
                            />
                        </div>
                        <div className="flex flex-col gap-2">
                            <Label htmlFor="tags">Tags</Label>
                            <div className="flex flex-wrap gap-1">
                                {form.data.tags.map((tag) => (
                                    <Badge key={tag} variant="secondary" className="gap-1">
                                        {tag}
                                        {canEdit && (
                                            <button
                                                type="button"
                                                aria-label={`Remove ${tag}`}
                                                onClick={() =>
                                                    form.setData(
                                                        'tags',
                                                        form.data.tags.filter((t) => t !== tag),
                                                    )
                                                }
                                            >
                                                ×
                                            </button>
                                        )}
                                    </Badge>
                                ))}
                            </div>
                            <Input
                                id="tags"
                                placeholder="Add a tag and press Enter"
                                value={tagInput}
                                onChange={(e) => setTagInput(e.target.value)}
                                onKeyDown={(event) => {
                                    if (event.key === 'Enter' || event.key === ',') {
                                        event.preventDefault();
                                        addTag();
                                    }
                                }}
                                onBlur={addTag}
                            />
                            <InputError message={form.errors.tags} />
                        </div>
                        <div className="flex flex-col gap-2">
                            <Label htmlFor="folder">Folder</Label>
                            <FolderSelect
                                id="folder"
                                folders={tree}
                                value={form.data.folder_id}
                                onChange={(id) => form.setData('folder_id', id)}
                            />
                        </div>
                    </fieldset>
                    {canEdit && (
                        <Button type="submit" disabled={form.processing || !form.isDirty}>
                            Save changes
                        </Button>
                    )}
                </form>
            </CardContent>
        </Card>
    );
}

function MetadataTable({
    asset,
    metadata,
    uploader,
    location,
    path,
}: {
    asset: Asset;
    metadata: Props['metadata'];
    uploader: string | null;
    location: string;
    path: string;
}) {
    const rows: [string, string][] = [
        ['Public ID', asset.public_id],
        ['Type', asset.mime_type],
        ['Size', formatBytes(asset.size)],
        ['Dimensions', asset.width && asset.height ? `${asset.width} × ${asset.height}px` : '—'],
        ['Average color', asset.dominant_color ?? '—'],
        ['Uploaded by', uploader ?? '—'],
        ['Storage', location],
        ['Path', path],
        ...Object.entries(metadata?.exif ?? {}).map(
            ([key, value]) =>
                [key.replace(/_/g, ' ').replace(/^\w/, (c) => c.toUpperCase()), String(value)] as [string, string],
        ),
    ];

    return (
        <dl className="grid grid-cols-[auto_1fr] gap-x-6 gap-y-2 text-sm">
            {rows.map(([label, value]) => (
                <div key={label} className="contents">
                    <dt className="text-muted-foreground">{label}</dt>
                    <dd className="min-w-0 truncate" title={value}>
                        {value}
                    </dd>
                </div>
            ))}
            {!asset.analyzed && asset.transformable && (
                <p className="col-span-2 text-xs text-muted-foreground">Still analyzing this image…</p>
            )}
            {metadata?.error && <p className="col-span-2 text-xs text-destructive">{metadata.error}</p>}
        </dl>
    );
}
