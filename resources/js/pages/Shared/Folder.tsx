import { Head, Link } from '@inertiajs/react';
import { OpenDamImage } from '@open-dam/react';
import { Download, Folder as FolderIcon, Loader2 } from 'lucide-react';
import { useState } from 'react';

import EmptyState from '@/components/empty-state';
import AssetThumbnail from '@/components/asset-thumbnail';
import Pagination from '@/components/pagination';
import { Button } from '@/components/ui/button';
import { Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle } from '@/components/ui/dialog';
import PublicLayout from '@/layouts/public-layout';
import { formatBytes } from '@/lib/format';
import type { Asset, Folder, Paginated } from '@/types';

interface Share {
    token: string;
    name: string;
    allow_download: boolean;
}

export interface Props {
    share: Share;
    folder: Folder;
    breadcrumbs: Folder[];
    folders: Folder[];
    assets: Paginated<Asset>;
}

export default function SharedFolder({ share, folder, breadcrumbs, folders, assets }: Props) {
    const [open, setOpen] = useState<Asset | null>(null);
    const base = `/s/${share.token}`;

    return (
        <PublicLayout title={share.name}>
            <Head title={share.name} />
            <nav className="flex flex-wrap items-center gap-1 text-sm text-muted-foreground">
                {breadcrumbs.map((crumb, index) => (
                    <span key={crumb.id} className="flex items-center gap-1">
                        {index > 0 && <span>/</span>}
                        {crumb.id === folder.id ? (
                            <span className="font-medium text-foreground">{crumb.name}</span>
                        ) : (
                            <Link href={index === 0 ? base : `${base}?folder=${crumb.id}`} className="hover:underline">
                                {crumb.name}
                            </Link>
                        )}
                    </span>
                ))}
            </nav>

            {folders.length > 0 && (
                <div className="grid grid-cols-2 gap-3 sm:grid-cols-3 lg:grid-cols-5">
                    {folders.map((child) => (
                        <Link
                            key={child.id}
                            href={`${base}?folder=${child.id}`}
                            className="lift flex items-center gap-3 rounded-lg border bg-card p-3 text-sm"
                        >
                            <FolderIcon className="size-5 text-muted-foreground" />
                            <span className="truncate font-medium">{child.name}</span>
                        </Link>
                    ))}
                </div>
            )}

            {assets.data.length === 0 && folders.length === 0 ? (
                <EmptyState icon={FolderIcon}>This folder is empty.</EmptyState>
            ) : (
                <div className="grid grid-cols-2 gap-4 sm:grid-cols-3 lg:grid-cols-5">
                    {assets.data.map((asset) => (
                        <button
                            key={asset.id}
                            type="button"
                            onClick={() => setOpen(asset)}
                            className="lift flex flex-col overflow-hidden rounded-lg border bg-card text-left"
                        >
                            <div className="aspect-square bg-muted">
                                <AssetThumbnail asset={asset} />
                            </div>
                            <p className="truncate p-2 text-sm font-medium">{asset.title}</p>
                        </button>
                    ))}
                </div>
            )}
            <Pagination links={assets.links} />

            <Dialog open={open !== null} onOpenChange={(next) => !next && setOpen(null)}>
                {open && (
                    <DialogContent className="sm:max-w-4xl">
                        <DialogHeader>
                            <DialogTitle>{open.title}</DialogTitle>
                            <DialogDescription>
                                {open.filename} · {formatBytes(open.size)}
                            </DialogDescription>
                        </DialogHeader>
                        <div className="flex max-h-[65vh] items-center justify-center overflow-hidden rounded-lg bg-muted">
                            {open.urls.preview ? (
                                <OpenDamImage
                                    src={open.urls.preview}
                                    alt={open.alt_text ?? open.title}
                                    loader={<Loader2 className="size-5 animate-spin text-muted-foreground" />}
                                    className="max-h-[65vh] max-w-full object-contain"
                                />
                            ) : (
                                <div className="size-40">
                                    <AssetThumbnail asset={open} />
                                </div>
                            )}
                        </div>
                        {share.allow_download && (
                            <Button asChild className="self-end">
                                <a href={`${base}/assets/${open.id}/download`}>
                                    <Download /> Download original
                                </a>
                            </Button>
                        )}
                    </DialogContent>
                )}
            </Dialog>
        </PublicLayout>
    );
}
