import { Link, router, useForm, usePage } from '@inertiajs/react';
import { OpenDamImage } from '@open-dam/react';
import { fixedFormat, type Step, toTransformationString } from '@open-dam/url';
import {
    ChevronLeft,
    ChevronRight,
    Download,
    ExternalLink,
    Loader2,
    Lock,
    Share2,
    SlidersHorizontal,
    Trash2,
    X,
} from 'lucide-react';
import { type FormEvent, type ReactNode, useState } from 'react';

import PageHeader from '@/components/page-header';
import SearchInput from '@/components/search-input';
import AssetThumbnail from '@/components/asset-thumbnail';
import ConfirmButton from '@/components/confirm-button';
import CopyButton from '@/components/copy-button';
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
import { Card, CardAction, CardContent, CardHeader, CardTitle } from '@/components/ui/card';
import {
    Dialog,
    DialogContent,
    DialogDescription,
    DialogHeader,
    DialogTitle,
    DialogTrigger,
} from '@/components/ui/dialog';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { Textarea } from '@/components/ui/textarea';
import { useTransformationUrl } from '@/hooks/use-transformation-url';
import { useSearchParam } from '@/hooks/use-search-param';
import AppLayout from '@/layouts/app-layout';
import { fileSummary, formatBytes, formatDate, formatDateTime } from '@/lib/format';
import { cn } from '@/lib/utils';
import type { Asset, Folder, Paginated, SharedProps } from '@/types';

interface Share {
    id: number;
    name: string;
    url: string;
    expires_at: string | null;
    has_password: boolean;
    allow_download: boolean;
}

interface PresetLink {
    name: string;
    transformation: string;
    url: string;
}

export interface Props {
    asset: Asset;
    metadata: { exif?: Record<string, string | number>; has_alpha?: boolean; error?: string } | null;
    uploader: string | null;
    location: string;
    /** Where the original lives inside its storage location. */
    path: string;
    breadcrumbs: Folder[];
    shares: Share[];
    /** A page of the asset's URLs through the organization's presets; none for files that can't be transformed. */
    presets: Paginated<PresetLink> | null;
    /** What the preset links are narrowed to. */
    preset_search: string | null;
    /** Every preset's name, for the transformation editor. */
    preset_names: string[];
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
    preset_search,
    preset_names,
    tree,
}: Props) {
    const { auth } = usePage<SharedProps>().props;
    const can = auth?.can;

    return (
        <AppLayout header={<AssetBreadcrumbs breadcrumbs={breadcrumbs} title={asset.title} />}>
            <PageHeader
                title={asset.title}
                badge={
                    asset.visibility === 'private' && (
                        <Badge variant="secondary">
                            <Lock /> Private
                        </Badge>
                    )
                }
                description={fileSummary(asset.filename, asset)}
                actions={
                    <>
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
                        <Button asChild>
                            <a href={asset.urls.original} download={asset.filename}>
                                <Download /> Download
                            </a>
                        </Button>
                        {can?.delete_assets && (
                            <ConfirmButton
                                trigger={
                                    <Button
                                        variant="ghost"
                                        size="icon"
                                        aria-label="Move to trash"
                                        title="Move to trash"
                                        className="text-muted-foreground hover:text-destructive"
                                    >
                                        <Trash2 />
                                    </Button>
                                }
                                title="Move this asset to the trash?"
                                description="Its URLs stop working right away. You can restore it from the trash."
                                action="Move to trash"
                                onConfirm={() => router.delete(`/assets/${asset.id}`)}
                            />
                        )}
                    </>
                }
            />

            <div className="grid items-start gap-6 xl:grid-cols-[minmax(0,1fr)_24rem]">
                <div className="flex min-w-0 flex-col gap-6">
                    <AssetPreview asset={asset} transparent={metadata?.has_alpha ?? false} />
                    <DetailsCard asset={asset} tree={tree} canEdit={can?.edit_assets ?? false} />
                </div>
                <div className="flex min-w-0 flex-col gap-6">
                    <LinksCard
                        asset={asset}
                        presets={presets}
                        presetSearch={preset_search}
                        presetNames={preset_names}
                        shares={shares}
                    />
                    <InformationCard
                        asset={asset}
                        metadata={metadata}
                        uploader={uploader}
                        location={location}
                        path={path}
                    />
                </div>
            </div>
        </AppLayout>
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

function AssetPreview({ asset, transparent }: { asset: Asset; transparent: boolean }) {
    return (
        <div className="flex min-h-64 items-center justify-center overflow-hidden rounded-xl border bg-muted/40">
            {asset.urls.preview ? (
                <OpenDamImage
                    priority
                    src={asset.urls.preview}
                    alt={asset.alt_text ?? asset.title}
                    background={transparent ? undefined : asset.dominant_color}
                    loader={<Loader2 className="size-5 animate-spin text-muted-foreground" />}
                    className={cn('max-h-[65svh] max-w-full object-contain', transparent && 'checkerboard')}
                />
            ) : asset.kind === 'video' ? (
                <video src={asset.urls.original} controls className="max-h-[65svh] max-w-full" />
            ) : asset.kind === 'audio' ? (
                <audio src={asset.urls.original} controls className="w-full max-w-md" />
            ) : (
                <div className="size-48">
                    <AssetThumbnail asset={asset} className="rounded-xl" />
                </div>
            )}
        </div>
    );
}

function DetailsCard({ asset, tree, canEdit }: { asset: Asset; tree: Folder[]; canEdit: boolean }) {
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
        <Card>
            <CardHeader>
                <CardTitle>Details</CardTitle>
            </CardHeader>
            <CardContent>
                <form onSubmit={submit} className="flex flex-col gap-4">
                    <fieldset disabled={!canEdit} className="grid gap-4 sm:grid-cols-2">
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
                            <Label htmlFor="folder">Folder</Label>
                            <FolderSelect
                                id="folder"
                                folders={tree}
                                value={form.data.folder_id}
                                onChange={(id) => form.setData('folder_id', id)}
                            />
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
                                rows={2}
                                value={form.data.description}
                                onChange={(e) => form.setData('description', e.target.value)}
                            />
                        </div>
                        <div className="flex flex-col gap-2 sm:col-span-2">
                            <Label htmlFor="tags">Tags</Label>
                            {form.data.tags.length > 0 && (
                                <div className="flex flex-wrap gap-1">
                                    {form.data.tags.map((tag) => (
                                        <Badge key={tag} variant="secondary">
                                            {tag}
                                            {canEdit && (
                                                <button
                                                    type="button"
                                                    aria-label={`Remove ${tag}`}
                                                    className="-mr-1 rounded-full opacity-60 hover:opacity-100"
                                                    onClick={() =>
                                                        form.setData(
                                                            'tags',
                                                            form.data.tags.filter((t) => t !== tag),
                                                        )
                                                    }
                                                >
                                                    <X className="size-3" />
                                                </button>
                                            )}
                                        </Badge>
                                    ))}
                                </div>
                            )}
                            {canEdit ? (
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
                            ) : (
                                form.data.tags.length === 0 && <p className="text-sm text-muted-foreground">No tags</p>
                            )}
                            <InputError message={form.errors.tags} />
                        </div>
                    </fieldset>
                    {canEdit && (
                        <Button type="submit" className="self-end" disabled={form.processing || !form.isDirty}>
                            Save changes
                        </Button>
                    )}
                </form>
            </CardContent>
        </Card>
    );
}

function LinksCard({
    asset,
    presets,
    presetSearch,
    presetNames,
    shares,
}: {
    asset: Asset;
    presets: Paginated<PresetLink> | null;
    presetSearch: string | null;
    presetNames: string[];
    shares: Share[];
}) {
    const expires = new URL(asset.urls.original, window.location.href).searchParams.get('expires');

    return (
        <Card>
            <CardHeader>
                <CardTitle>Links</CardTitle>
                {asset.transformable && (
                    <CardAction>
                        <TransformDialog asset={asset} presets={presetNames} />
                    </CardAction>
                )}
            </CardHeader>
            <CardContent className="flex flex-col gap-4">
                <LinkGroup>
                    <LinkRow
                        label="Original"
                        detail={`${asset.extension.toUpperCase()} · ${formatBytes(asset.size)}`}
                        url={asset.urls.original}
                    />
                </LinkGroup>
                {presets && (presets.total > 0 || presetSearch) && (
                    <LinkGroup
                        title="Presets"
                        action={<PresetPager presets={presets} />}
                        intro={
                            <>
                                {(presets.total > presets.per_page || presetSearch) && (
                                    <PresetSearch asset={asset} current={presetSearch ?? ''} />
                                )}
                                {presets.total === 0 && (
                                    <p className="py-1.5 text-sm text-muted-foreground">
                                        No preset matches “{presetSearch}”.
                                    </p>
                                )}
                            </>
                        }
                    >
                        {presets.data.map((preset) => (
                            <LinkRow
                                key={preset.name}
                                label={preset.name}
                                detail={<code>{preset.transformation}</code>}
                                url={preset.url}
                            />
                        ))}
                    </LinkGroup>
                )}
                {expires && (
                    <p className="flex gap-2 text-xs text-muted-foreground">
                        <Lock className="mt-px size-3 shrink-0" />
                        <span>
                            This asset is private, so these links are signed and stop working after{' '}
                            {formatDateTime(new Date(Number(expires) * 1000).toISOString())}. For lasting access, use a
                            share link.
                        </span>
                    </p>
                )}
                {shares.length > 0 && (
                    <LinkGroup
                        title="Share links"
                        action={
                            <Link href="/share-links" className="text-xs text-muted-foreground hover:text-foreground">
                                Manage
                            </Link>
                        }
                    >
                        {shares.map((share) => (
                            <LinkRow key={share.id} label={share.name} detail={shareDetail(share)} url={share.url} />
                        ))}
                    </LinkGroup>
                )}
            </CardContent>
        </Card>
    );
}

/** Narrows the preset links as you type, reloading only them. */
function PresetSearch({ asset, current }: { asset: Asset; current: string }) {
    const [search, setSearch] = useSearchParam(current, (text) =>
        router.get(`/assets/${asset.id}`, text ? { preset_search: text } : {}, {
            only: ['presets', 'preset_search'],
            preserveState: true,
            preserveScroll: true,
            replace: true,
        }),
    );

    return (
        <SearchInput
            aria-label="Search presets"
            placeholder="Search presets"
            className="[&_input]:h-7 [&_input]:text-xs"
            value={search}
            onChange={(event) => setSearch(event.target.value)}
        />
    );
}

/** Pages through the preset links, reloading only them. */
function PresetPager({ presets }: { presets: Paginated<PresetLink> }) {
    if (presets.last_page <= 1) return null;

    const step = (url: string | null, label: string, Icon: typeof ChevronLeft) =>
        url ? (
            <Button variant="ghost" size="icon-xs" asChild>
                <Link href={url} only={['presets']} preserveScroll preserveState aria-label={label} title={label}>
                    <Icon />
                </Link>
            </Button>
        ) : (
            <Button variant="ghost" size="icon-xs" disabled aria-label={label}>
                <Icon />
            </Button>
        );

    return (
        <div className="flex items-center gap-1 text-xs text-muted-foreground tabular-nums">
            {step(presets.prev_page_url, 'Previous presets', ChevronLeft)}
            <span>
                {presets.from}–{presets.to} of {presets.total}
            </span>
            {step(presets.next_page_url, 'Next presets', ChevronRight)}
        </div>
    );
}

function shareDetail(share: Share): string {
    const notes = [
        share.has_password && 'Password',
        share.expires_at && `Until ${formatDate(share.expires_at)}`,
        !share.allow_download && 'No download',
    ].filter(Boolean);

    return notes.length > 0 ? notes.join(' · ') : 'Anyone with the link';
}

function LinkGroup({
    title,
    action,
    intro,
    children,
}: {
    title?: string;
    action?: ReactNode;
    /** What comes between the title and the links, such as a search field. */
    intro?: ReactNode;
    children: ReactNode;
}) {
    return (
        <section className="flex flex-col gap-1">
            {title && (
                <div className="flex items-center justify-between">
                    <h3 className="text-xs font-medium text-muted-foreground uppercase">{title}</h3>
                    {action}
                </div>
            )}
            {intro}
            <ul className="-mx-2 flex flex-col">{children}</ul>
        </section>
    );
}

function LinkRow({ label, detail, url }: { label: string; detail: ReactNode; url: string }) {
    return (
        <li className="flex items-center gap-1 rounded-md px-2 py-1.5 hover:bg-muted/50">
            <div className="min-w-0 flex-1">
                <p className="truncate text-sm font-medium">{label}</p>
                <p className="truncate text-xs text-muted-foreground">{detail}</p>
            </div>
            <CopyButton value={url} label={`Copy ${label} link`} iconOnly />
            <Button variant="ghost" size="icon-sm" asChild>
                <a href={url} target="_blank" rel="noreferrer" aria-label={`Open ${label}`} title="Open in a new tab">
                    <ExternalLink />
                </a>
            </Button>
        </li>
    );
}

function TransformDialog({ asset, presets }: { asset: Asset; presets: string[] }) {
    const [steps, setSteps] = useState<Step[]>([{ crop: 'limit', width: 800, format: 'auto' }]);

    return (
        <Dialog>
            <DialogTrigger asChild>
                <Button variant="outline" size="sm">
                    <SlidersHorizontal /> Transform
                </Button>
            </DialogTrigger>
            <DialogContent className="max-h-[calc(100svh-2rem)] overflow-y-auto sm:max-w-5xl">
                <DialogHeader>
                    <DialogTitle>Transform</DialogTitle>
                    <DialogDescription>
                        Resize, crop, or convert this image, then copy the URL that delivers the result.
                    </DialogDescription>
                </DialogHeader>
                <TransformWorkbench asset={asset} steps={steps} onChange={setSteps} presets={presets} />
            </DialogContent>
        </Dialog>
    );
}

function TransformWorkbench({
    asset,
    steps,
    onChange,
    presets,
}: {
    asset: Asset;
    steps: Step[];
    onChange: (steps: Step[]) => void;
    presets: string[];
}) {
    const transformation = toTransformationString(steps);
    const extension = fixedFormat(steps) ?? asset.extension;
    const preview = useTransformationUrl(`/assets/${asset.id}/urls`, { transformation, extension });

    return (
        <div className="grid gap-6 md:grid-cols-[minmax(0,1.2fr)_minmax(0,1fr)]">
            <TransformationEditor value={steps} onChange={onChange} presets={presets} />
            <div className="md:sticky md:top-0 md:self-start">
                <TransformationPreview {...preview} />
            </div>
        </div>
    );
}

function InformationCard({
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
    const rows: [string, ReactNode][] = [
        ['Type', asset.mime_type],
        ['Size', formatBytes(asset.size)],
        ['Dimensions', asset.width && asset.height ? `${asset.width} × ${asset.height} px` : null],
        ['Color', asset.dominant_color && <ColorValue color={asset.dominant_color} />],
        ['Transparency', metadata?.has_alpha && 'Yes'],
        ['Uploaded', formatDateTime(asset.created_at)],
        ['Uploaded by', uploader],
        ['Storage', location],
        ['Path', <code className="text-xs break-all">{path}</code>],
        ['Public ID', <code className="text-xs break-all">{asset.public_id}</code>],
    ];
    const exif = Object.entries(metadata?.exif ?? {}).map(([key, value]): [string, ReactNode] => [
        key.replace(/_/g, ' ').replace(/^\w/, (c) => c.toUpperCase()),
        String(value),
    ]);

    return (
        <Card>
            <CardHeader>
                <CardTitle>Information</CardTitle>
            </CardHeader>
            <CardContent className="flex flex-col gap-4">
                <InfoList rows={rows.filter(([, value]) => value)} />
                {exif.length > 0 && (
                    <section className="flex flex-col gap-2">
                        <h3 className="text-xs font-medium text-muted-foreground uppercase">EXIF</h3>
                        <InfoList rows={exif} />
                    </section>
                )}
                {!asset.analyzed && asset.transformable && (
                    <p className="text-xs text-muted-foreground">Still analyzing this image…</p>
                )}
                {metadata?.error && <p className="text-xs text-destructive">{metadata.error}</p>}
            </CardContent>
        </Card>
    );
}

function InfoList({ rows }: { rows: [string, ReactNode][] }) {
    return (
        <dl className="grid grid-cols-[auto_minmax(0,1fr)] gap-x-4 gap-y-2 text-sm">
            {rows.map(([label, value]) => (
                <div key={label} className="contents">
                    <dt className="text-muted-foreground">{label}</dt>
                    <dd className="break-words">{value}</dd>
                </div>
            ))}
        </dl>
    );
}

function ColorValue({ color }: { color: string }) {
    return (
        <span className="inline-flex items-center gap-2">
            <span className="size-3.5 rounded-sm border" style={{ backgroundColor: color }} />
            <code className="text-xs">{color}</code>
        </span>
    );
}
