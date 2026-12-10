import { Link, router, usePage } from '@inertiajs/react';
import { Lock, Share2 } from 'lucide-react';

import ConfirmButton from '@/components/confirm-button';
import CopyButton from '@/components/copy-button';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import AppLayout from '@/layouts/app-layout';
import { formatDate } from '@/lib/format';
import type { SharedProps } from '@/types';

interface ShareLinkRow {
    id: number;
    name: string;
    url: string;
    target: string | null;
    target_type: 'asset' | 'folder';
    asset_id: number | null;
    folder_id: number | null;
    creator: string | null;
    has_password: boolean;
    allow_download: boolean;
    expires_at: string | null;
    expired: boolean;
    view_count: number;
    last_viewed_at: string | null;
    created_at: string;
}

export interface Props {
    links: ShareLinkRow[];
}

export default function ShareLinksIndex({ links }: Props) {
    const canEdit = usePage<SharedProps>().props.auth?.can.share_assets ?? false;

    return (
        <AppLayout header={<h1 className="text-sm font-medium">Share links</h1>}>
            <div>
                <h1 className="text-xl font-semibold">Share links</h1>
                <p className="text-sm text-muted-foreground">
                    Public links to assets and folders. Create them from an asset page or a folder's menu.
                </p>
            </div>
            {links.length === 0 ? (
                <div className="flex flex-col items-center gap-2 rounded-xl border border-dashed p-12 text-center">
                    <Share2 className="size-8 text-muted-foreground" />
                    <p className="font-medium">Nothing is shared yet</p>
                </div>
            ) : (
                <div className="rounded-xl border">
                    <Table>
                        <TableHeader>
                            <TableRow>
                                <TableHead>Name</TableHead>
                                <TableHead>Shares</TableHead>
                                <TableHead>Access</TableHead>
                                <TableHead className="text-right">Views</TableHead>
                                <TableHead />
                            </TableRow>
                        </TableHeader>
                        <TableBody>
                            {links.map((link) => (
                                <TableRow key={link.id} className={link.expired ? 'opacity-60' : undefined}>
                                    <TableCell>
                                        <p className="font-medium">{link.name}</p>
                                        <p className="text-xs text-muted-foreground">
                                            {link.creator ?? 'Someone'} · {formatDate(link.created_at)}
                                        </p>
                                    </TableCell>
                                    <TableCell>
                                        <Link
                                            className="hover:underline"
                                            href={
                                                link.asset_id
                                                    ? `/assets/${link.asset_id}`
                                                    : `/library?folder=${link.folder_id}`
                                            }
                                        >
                                            {link.target_type === 'folder' ? 'Folder: ' : ''}
                                            {link.target ?? '—'}
                                        </Link>
                                    </TableCell>
                                    <TableCell>
                                        <div className="flex flex-wrap gap-1">
                                            {link.has_password && (
                                                <Badge variant="secondary">
                                                    <Lock /> Password
                                                </Badge>
                                            )}
                                            {link.expires_at && (
                                                <Badge variant={link.expired ? 'destructive' : 'outline'}>
                                                    {link.expired ? 'Expired' : `Until ${formatDate(link.expires_at)}`}
                                                </Badge>
                                            )}
                                            {link.allow_download && <Badge variant="outline">Downloads</Badge>}
                                        </div>
                                    </TableCell>
                                    <TableCell className="text-right tabular-nums">{link.view_count}</TableCell>
                                    <TableCell>
                                        <div className="flex justify-end gap-2">
                                            <CopyButton value={link.url} label="Copy link" />
                                            {canEdit && (
                                                <ConfirmButton
                                                    trigger={
                                                        <Button variant="ghost" size="sm">
                                                            Revoke
                                                        </Button>
                                                    }
                                                    title="Revoke this link?"
                                                    description="People who have it will no longer be able to open it."
                                                    action="Revoke link"
                                                    onConfirm={() =>
                                                        router.delete(`/share-links/${link.id}`, {
                                                            preserveScroll: true,
                                                        })
                                                    }
                                                />
                                            )}
                                        </div>
                                    </TableCell>
                                </TableRow>
                            ))}
                        </TableBody>
                    </Table>
                </div>
            )}
        </AppLayout>
    );
}
