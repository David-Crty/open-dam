import { router, usePage } from '@inertiajs/react';
import { FolderX, RotateCcw, Trash2 } from 'lucide-react';

import EmptyState from '@/components/empty-state';
import PageHeader from '@/components/page-header';
import AssetThumbnail from '@/components/asset-thumbnail';
import ConfirmButton from '@/components/confirm-button';
import { PaginationFooter } from '@/components/pagination';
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
        <AppLayout title="Trash">
            <PageHeader
                title="Trash"
                description={`Trashed assets are deleted for good after ${retention_days} days. Their URLs no longer work.`}
            />

            {assets.data.length === 0 ? (
                <EmptyState icon={Trash2} title="The trash is empty" className="flex-1" />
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
                                    <p className="mt-1 flex items-start gap-1.5 text-xs text-warning">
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
            {assets.total > 0 && <PaginationFooter page={assets} />}
        </AppLayout>
    );
}
