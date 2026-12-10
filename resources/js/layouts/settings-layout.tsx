import { Link, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

import AppLayout from '@/layouts/app-layout';
import { cn } from '@/lib/utils';
import type { SharedProps } from '@/types';

export default function SettingsLayout({ title, children }: { title: string; children: ReactNode }) {
    const page = usePage<SharedProps>();
    const can = page.props.auth?.can;
    const tabs = [
        { title: 'Profile', href: '/settings/profile', visible: true },
        { title: 'API keys', href: '/settings/api-keys', visible: true },
        { title: 'General', href: '/settings/general', visible: can?.manage_settings },
        { title: 'Members', href: '/settings/members', visible: can?.manage_members },
        { title: 'Storage', href: '/settings/storage-locations', visible: can?.manage_storage },
        { title: 'Organizations', href: '/settings/organizations', visible: can?.administer },
        { title: 'Roles', href: '/settings/roles', visible: can?.administer },
        { title: 'Instance', href: '/settings/instance', visible: can?.administer },
    ].filter((tab) => tab.visible);

    return (
        <AppLayout header={<h1 className="truncate text-sm font-medium">Settings</h1>}>
            <div className="flex flex-col gap-6 lg:flex-row">
                <nav className="flex shrink-0 gap-1 overflow-x-auto lg:w-48 lg:flex-col">
                    {tabs.map((tab) => (
                        <Link
                            key={tab.href}
                            href={tab.href}
                            className={cn(
                                'rounded-md px-3 py-2 text-sm whitespace-nowrap hover:bg-muted',
                                page.url.startsWith(tab.href) && 'bg-muted font-medium',
                            )}
                        >
                            {tab.title}
                        </Link>
                    ))}
                </nav>
                <div className="flex max-w-3xl min-w-0 flex-1 flex-col gap-6">
                    <h2 className="text-lg font-semibold">{title}</h2>
                    {children}
                </div>
            </div>
        </AppLayout>
    );
}
