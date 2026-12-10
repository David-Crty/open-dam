import { router, usePage } from '@inertiajs/react';
import { FolderX, RotateCcw, Trash2 } from 'lucide-react';

import AssetThumbnail from '@/components/asset-thumbnail';
import ConfirmButton from '@/components/confirm-button';
import Pagination from '@/components/pagination';
import { Button } from '@/components/ui/button';
import AppLayout from '@/layouts/app-layout';
import { formatBytes, formatDate } from '@/lib/format';
import type { Asset, Paginated, SharedProps } from '@/types';

export interface Props {
    assets: Paginated<Asset>;
    retention_days: number;
}

export default function TrashIndex({ assets, retention_days }: Props) {
    const canEdit = usePage<SharedProps>().props.auth?.can.delete_assets ?? false;

    return (
        <AppLayout header={<h1 className="text-sm font-medium">Trash</h1>}>
            <div>
                <h1 className="text-xl font-semibold">Trash</h1>
                <p className="text-sm text-muted-foreground">
                    Trashed assets are deleted for good after {retention_days} days. Their URLs no longer work.
                </p>
            </div>

            {assets.data.length === 0 ? (
                <div className="flex flex-1 flex-col items-center justify-center gap-2 rounded-xl border border-dashed p-12 text-center">
                    <Trash2 className="size-8 text-muted-foreground" />
                    <p className="font-medium">The trash is empty</p>
                </div>
            ) : (
                <ul className="flex flex-col divide-y rounded-xl border">
                    {assets.data.map((asset) => (
                        <li key={asset.id} className="flex items-center gap-4 p-3">
                            <div className="size-14 shrink-0 overflow-hidden rounded-lg bg-muted">
                                <AssetThumbnail asset={{ ...asset, urls: { ...asset.urls, thumbnail: null } }} />
                            </div>
                            <div className="min-w-0 flex-1">
                                <p className="truncate font-medium">{asset.title}</p>
                                <p className="text-sm text-muted-foreground">
                                    {asset.filename} · {formatBytes(asset.size)} · trashed{' '}
                                    {formatDate(asset.deleted_at)}
                                </p>
                                {asset.deleted_folder_path && (
                                    <p className="mt-1 flex items-start gap-1.5 text-xs text-amber-700 dark:text-amber-400">
                                        <FolderX className="mt-px size-3.5 shrink-0" />
                                        <span>
                                            Its folder “{asset.deleted_folder_path}” was deleted, so restoring puts it
                                            at the root of the Library.
                                        </span>
                                    </p>
                                )}
                            </div>
                            {canEdit && (
                                <div className="flex gap-2">
                                    <Button
                                        variant="outline"
                                        size="sm"
                                        onClick={() =>
                                            router.post(`/trash/${asset.id}/restore`, {}, { preserveScroll: true })
                                        }
                                    >
                                        <RotateCcw /> Restore
                                    </Button>
                                    <ConfirmButton
                                        trigger={
                                            <Button variant="destructive" size="sm">
                                                Delete forever
                                            </Button>
                                        }
                                        title="Delete this asset forever?"
                                        description="The original file and every rendition are removed. This can't be undone."
                                        action="Delete forever"
                                        onConfirm={() => router.delete(`/trash/${asset.id}`, { preserveScroll: true })}
                                    />
                                </div>
                            )}
                        </li>
                    ))}
                </ul>
            )}
            <Pagination links={assets.links} />
        </AppLayout>
    );
}
