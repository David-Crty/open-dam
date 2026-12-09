import { Head } from '@inertiajs/react';
import { Download } from 'lucide-react';

import AssetThumbnail from '@/components/asset-thumbnail';
import { Button } from '@/components/ui/button';
import PublicLayout from '@/layouts/public-layout';
import { formatBytes } from '@/lib/format';
import type { Asset } from '@/types';

interface Share {
    token: string;
    name: string;
    allow_download: boolean;
}

export interface Props {
    share: Share;
    asset: Asset;
}

export default function SharedShow({ share, asset }: Props) {
    return (
        <PublicLayout title={share.name}>
            <Head title={share.name} />
            <div className="flex flex-wrap items-center gap-3">
                <div className="min-w-0 flex-1">
                    <h1 className="truncate text-xl font-semibold">{asset.title}</h1>
                    <p className="text-sm text-muted-foreground">
                        {asset.filename} · {formatBytes(asset.size)}
                        {asset.width && asset.height ? ` · ${asset.width}×${asset.height}` : ''}
                    </p>
                </div>
                {share.allow_download && (
                    <Button asChild>
                        <a href={`/s/${share.token}/assets/${asset.id}/download`}>
                            <Download /> Download original
                        </a>
                    </Button>
                )}
            </div>
            <div className="flex min-h-64 items-center justify-center overflow-hidden rounded-xl border bg-background">
                {asset.urls.preview ? (
                    <img
                        src={asset.urls.preview}
                        alt={asset.alt_text ?? asset.title}
                        className="max-h-[75vh] max-w-full object-contain"
                    />
                ) : (
                    <div className="size-48">
                        <AssetThumbnail asset={asset} />
                    </div>
                )}
            </div>
            {asset.description && (
                <p className="text-sm whitespace-pre-line text-muted-foreground">{asset.description}</p>
            )}
        </PublicLayout>
    );
}
