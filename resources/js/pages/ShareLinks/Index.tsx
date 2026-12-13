import { Link, router, usePage } from '@inertiajs/react';
import { OpenDamImage } from '@open-dam/react';
import { Download, ExternalLink, Folder, ImageIcon, LockKeyhole, Share2 } from 'lucide-react';
import type { LucideIcon } from 'lucide-react';

import ConfirmButton from '@/components/confirm-button';
import CopyButton from '@/components/copy-button';
import EmptyState from '@/components/empty-state';
import PageHeader from '@/components/page-header';
import { PaginationFooter } from '@/components/pagination';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import { Tabs, TabsContent, TabsList, TabsTrigger } from '@/components/ui/tabs';
import { Tooltip, TooltipContent, TooltipTrigger } from '@/components/ui/tooltip';
import AppLayout from '@/layouts/app-layout';
import { formatDate, formatRelative } from '@/lib/format';
import { cn } from '@/lib/utils';
import type { Paginated, SharedProps } from '@/types';

interface ShareLinkRow {
    id: number;
    name: string;
    url: string;
    target: string | null;
    target_type: 'asset' | 'folder';
    asset_id: number | null;
    folder_id: number | null;
    target_thumbnail: string | null;
    creator: string | null;
    has_password: boolean;
    allow_download: boolean;
    expires_at: string | null;
    expired: boolean;
    view_count: number;
    last_viewed_at: string | null;
    created_at: string;
}

type Status = 'active' | 'expired';

export interface Props {
    links: Paginated<ShareLinkRow>;
    filters: { status: Status | null };
    counts: { all: number; active: number; expired: number };
}

const STATUSES: { value: Status | 'all'; label: string }[] = [
    { value: 'all', label: 'All' },
    { value: 'active', label: 'Active' },
    { value: 'expired', label: 'Expired' },
];

const EXPIRING_SOON = 7 * 24 * 3600 * 1000;

export default function ShareLinksIndex({ links, filters, counts }: Props) {
    const canEdit = usePage<SharedProps>().props.auth?.can.share_assets ?? false;
    const status = filters.status ?? 'all';
    const showStatus = (next: string) =>
        router.get('/share-links', next === 'all' ? {} : { status: next }, {
            preserveScroll: true,
            preserveState: true,
        });

    return (
        <AppLayout title="Share links">
            <PageHeader
                title="Share links"
                description="Public links to assets and folders. Create them from an asset page or a folder's menu."
            />
            {counts.all === 0 ? (
                <EmptyState
                    icon={Share2}
                    title="Nothing is shared yet"
                    action={
                        <Button variant="outline" size="sm" asChild>
                            <Link href="/library">Go to the library</Link>
                        </Button>
                    }
                >
                    Share an asset from its page, or a folder from its menu. Its link shows up here, with how often it's
                    opened.
                </EmptyState>
            ) : (
                <Tabs value={status} onValueChange={showStatus} className="gap-4">
                    <TabsList>
                        {STATUSES.map(({ value, label }) => (
                            <TabsTrigger key={value} value={value} className="gap-2 px-3">
                                {label}
                                <span className="text-xs text-muted-foreground tabular-nums">
                                    {counts[value].toLocaleString()}
                                </span>
                            </TabsTrigger>
                        ))}
                    </TabsList>
                    <TabsContent value={status} className="flex flex-col gap-4">
                        {links.data.length === 0 ? (
                            <EmptyState className="p-8">No {status} links.</EmptyState>
                        ) : (
                            <div className="rounded-xl border">
                                <Table>
                                    <TableHeader>
                                        <TableRow>
                                            <TableHead>Name</TableHead>
                                            <TableHead>Shares</TableHead>
                                            <TableHead>Status</TableHead>
                                            <TableHead className="hidden md:table-cell">Views</TableHead>
                                            <TableHead />
                                        </TableRow>
                                    </TableHeader>
                                    <TableBody>
                                        {links.data.map((link) => (
                                            <TableRow key={link.id}>
                                                <TableCell className={cn(link.expired && 'opacity-60')}>
                                                    <p className="font-medium">{link.name}</p>
                                                    <p className="text-xs text-muted-foreground">
                                                        {link.creator ?? 'Someone'} · {formatDate(link.created_at)}
                                                    </p>
                                                </TableCell>
                                                <TableCell className={cn(link.expired && 'opacity-60')}>
                                                    <Target link={link} />
                                                </TableCell>
                                                <TableCell>
                                                    <div className="flex items-center gap-1.5">
                                                        <StatusBadge link={link} />
                                                        {link.has_password && (
                                                            <Protection icon={LockKeyhole} label="Password">
                                                                Opens with a password
                                                            </Protection>
                                                        )}
                                                        {link.allow_download && (
                                                            <Protection icon={Download} label="Downloads">
                                                                Visitors can download the originals
                                                            </Protection>
                                                        )}
                                                    </div>
                                                </TableCell>
                                                <TableCell className="hidden md:table-cell">
                                                    <p className="tabular-nums">
                                                        {link.view_count} {link.view_count === 1 ? 'view' : 'views'}
                                                    </p>
                                                    {link.last_viewed_at && (
                                                        <p className="text-xs text-muted-foreground">
                                                            Last viewed {formatRelative(link.last_viewed_at)}
                                                        </p>
                                                    )}
                                                </TableCell>
                                                <TableCell>
                                                    <div className="flex items-center justify-end gap-1">
                                                        <CopyButton value={link.url} label="Copy link" iconOnly />
                                                        <Button variant="ghost" size="icon-sm" asChild>
                                                            <a
                                                                href={link.url}
                                                                target="_blank"
                                                                rel="noreferrer"
                                                                aria-label="Open link"
                                                                title="Open link"
                                                            >
                                                                <ExternalLink />
                                                            </a>
                                                        </Button>
                                                        {canEdit && (
                                                            <ConfirmButton
                                                                trigger={
                                                                    <Button variant="ghost" size="sm">
                                                                        Revoke
                                                                    </Button>
                                                                }
                                                                title={`Revoke “${link.name}”?`}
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
                        <PaginationFooter page={links} />
                    </TabsContent>
                </Tabs>
            )}
        </AppLayout>
    );
}

/** The asset or folder a link opens, with its thumbnail and a way to it in the library. */
function Target({ link }: { link: ShareLinkRow }) {
    const folder = link.target_type === 'folder';

    return (
        <div className="flex min-w-0 items-center gap-3">
            <span className="flex size-8 shrink-0 items-center justify-center overflow-hidden rounded-md border bg-muted text-muted-foreground">
                {link.target_thumbnail ? (
                    <OpenDamImage fill src={link.target_thumbnail} alt="" className="object-cover" />
                ) : folder ? (
                    <Folder className="size-4" />
                ) : (
                    <ImageIcon className="size-4" />
                )}
            </span>
            <div className="flex min-w-0 flex-col">
                {link.target ? (
                    <Link
                        className="truncate hover:underline"
                        href={folder ? `/library?folder=${link.folder_id}` : `/assets/${link.asset_id}`}
                    >
                        {link.target}
                    </Link>
                ) : (
                    <span className="text-muted-foreground">Deleted</span>
                )}
                <span className="text-xs text-muted-foreground">{folder ? 'Folder' : 'Asset'}</span>
            </div>
        </div>
    );
}

function StatusBadge({ link }: { link: ShareLinkRow }) {
    if (link.expired) return <Badge variant="destructive">Expired</Badge>;
    if (!link.expires_at) return <Badge variant="success">Active</Badge>;

    const soon = Date.parse(link.expires_at) - Date.now() < EXPIRING_SOON;
    return (
        <Badge variant={soon ? 'warning' : 'success'} title={formatDate(link.expires_at)}>
            Expires {formatRelative(link.expires_at)}
        </Badge>
    );
}

function Protection({ icon: Icon, label, children }: { icon: LucideIcon; label: string; children: string }) {
    return (
        <Tooltip>
            <TooltipTrigger asChild>
                <span
                    tabIndex={0}
                    className="flex size-6 items-center justify-center rounded-md border text-muted-foreground outline-none focus-visible:ring-3 focus-visible:ring-ring/50"
                >
                    <Icon className="size-3.5" />
                    <span className="sr-only">{label}</span>
                </span>
            </TooltipTrigger>
            <TooltipContent>{children}</TooltipContent>
        </Tooltip>
    );
}
