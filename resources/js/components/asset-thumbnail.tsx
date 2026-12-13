import { OpenDamImage } from '@open-dam/react';
import { File, FileAudio, FileText, FileVideo, Image as ImageIcon } from 'lucide-react';

import { cn } from '@/lib/utils';
import type { Asset } from '@/types';

const icons = {
    image: ImageIcon,
    video: FileVideo,
    audio: FileAudio,
    document: FileText,
    other: File,
};

export default function AssetThumbnail({ asset, className }: { asset: Asset; className?: string }) {
    const icon = <FileIcon asset={asset} className={className} />;
    if (!asset.urls.thumbnail) return icon;

    return (
        <OpenDamImage
            fill
            src={asset.urls.thumbnail}
            alt={asset.alt_text ?? asset.title}
            background={asset.dominant_color}
            className={cn('object-cover', className)}
            fallback={icon}
        />
    );
}

/** The kind of file, for assets without a thumbnail or whose thumbnail fails. */
function FileIcon({ asset, className }: { asset: Asset; className?: string }) {
    const Icon = icons[asset.kind];

    return (
        <div className={cn('flex size-full flex-col items-center justify-center gap-2 bg-muted', className)}>
            <Icon className="size-10 text-muted-foreground" />
            <span data-extension className="text-xs font-medium text-muted-foreground uppercase">
                {asset.extension}
            </span>
        </div>
    );
}
