import { Head } from '@inertiajs/react';
import { OpenDamImage } from '@open-dam/react';
import { Download, Loader2 } from 'lucide-react';

import PageHeader from '@/components/page-header';
import AssetThumbnail from '@/components/asset-thumbnail';
import { Button } from '@/components/ui/button';
import PublicLayout from '@/layouts/public-layout';
import { fileSummary } from '@/lib/format';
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
            <PageHeader
                title={asset.title}
                description={fileSummary(asset.filename, asset)}
                actions={
                    share.allow_download && (
                        <Button asChild>
                            <a href={`/s/${share.token}/assets/${asset.id}/download`}>
                                <Download /> Download original
                            </a>
                        </Button>
                    )
                }
            />
            <div className="flex min-h-64 items-center justify-center overflow-hidden rounded-xl border bg-background">
                {asset.urls.preview ? (
                    <OpenDamImage
                        priority
                        src={asset.urls.preview}
                        alt={asset.alt_text ?? asset.title}
                        loader={<Loader2 className="size-5 animate-spin text-muted-foreground" />}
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
