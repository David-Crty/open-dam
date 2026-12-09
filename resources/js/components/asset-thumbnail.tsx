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
    if (asset.urls.thumbnail) {
        return (
            <img
                src={asset.urls.thumbnail}
                alt={asset.alt_text ?? asset.title}
                loading="lazy"
                className={cn('size-full object-cover', className)}
                style={{ backgroundColor: asset.dominant_color ?? undefined }}
            />
        );
    }

    const Icon = icons[asset.kind];
    return (
        <div className={cn('flex size-full flex-col items-center justify-center gap-2 bg-muted', className)}>
            <Icon className="size-10 text-muted-foreground" />
            <span className="text-xs font-medium text-muted-foreground uppercase">{asset.extension}</span>
        </div>
    );
}
