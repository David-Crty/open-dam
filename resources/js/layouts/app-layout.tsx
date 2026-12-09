import { Link, router, usePage } from '@inertiajs/react';
import {
    FolderOpen,
    Images,
    KeyRound,
    LogOut,
    Moon,
    Share2,
    SlidersHorizontal,
    Sun,
    Trash2,
    User as UserIcon,
    Users,
    HardDrive,
    ChevronsUpDown,
} from 'lucide-react';
import { type ReactNode, useEffect } from 'react';
import { toast } from 'sonner';

import { Avatar, AvatarFallback } from '@/components/ui/avatar';
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuItem,
    DropdownMenuLabel,
    DropdownMenuSeparator,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import {
    Sidebar,
    SidebarContent,
    SidebarFooter,
    SidebarGroup,
    SidebarGroupContent,
    SidebarGroupLabel,
    SidebarHeader,
    SidebarInset,
    SidebarMenu,
    SidebarMenuButton,
    SidebarMenuItem,
    SidebarProvider,
    SidebarTrigger,
} from '@/components/ui/sidebar';
import { Toaster } from '@/components/ui/sonner';
import { TooltipProvider } from '@/components/ui/tooltip';
import { useAppearance } from '@/lib/appearance';
import type { SharedProps } from '@/types';

interface NavItem {
    title: string;
    href: string;
    icon: typeof Images;
    visible?: boolean;
}

export default function AppLayout({ children, header }: { children: ReactNode; header?: ReactNode }) {
    const page = usePage<SharedProps>();
    const { auth, name } = page.props;
    const url = page.url;
    useFlashToasts();

    const library: NavItem[] = [
        { title: 'Library', href: '/library', icon: Images },
        { title: 'Presets', href: '/presets', icon: SlidersHorizontal },
        { title: 'Share links', href: '/share-links', icon: Share2 },
        { title: 'Trash', href: '/trash', icon: Trash2 },
    ];
    const settings: NavItem[] = [
        { title: 'Profile', href: '/settings/profile', icon: UserIcon },
        { title: 'API keys', href: '/settings/api-keys', icon: KeyRound },
        { title: 'Team', href: '/settings/users', icon: Users, visible: auth?.can.administer },
        { title: 'Storage', href: '/settings/storage-locations', icon: HardDrive, visible: auth?.can.administer },
    ];

    return (
        <TooltipProvider>
            <SidebarProvider>
                <Sidebar collapsible="icon">
                    <SidebarHeader>
                        <SidebarMenu>
                            <SidebarMenuItem>
                                <SidebarMenuButton size="lg" asChild>
                                    <Link href="/library">
                                        <div className="flex aspect-square size-8 items-center justify-center rounded-lg bg-primary text-primary-foreground">
                                            <FolderOpen className="size-4" />
                                        </div>
                                        <div className="grid flex-1 text-left text-sm leading-tight">
                                            <span className="truncate font-semibold">{name}</span>
                                            <span className="truncate text-xs text-muted-foreground">
                                                Digital asset management
                                            </span>
                                        </div>
                                    </Link>
                                </SidebarMenuButton>
                            </SidebarMenuItem>
                        </SidebarMenu>
                    </SidebarHeader>
                    <SidebarContent>
                        <NavGroup label="Assets" items={library} url={url} />
                        <NavGroup label="Settings" items={settings} url={url} />
                    </SidebarContent>
                    <SidebarFooter>{auth && <UserMenu name={auth.user.name} email={auth.user.email} />}</SidebarFooter>
                </Sidebar>
                <SidebarInset>
                    <header className="flex h-14 shrink-0 items-center gap-2 border-b px-4">
                        <SidebarTrigger className="-ml-1" />
                        <div className="flex min-w-0 flex-1 items-center gap-2">{header}</div>
                    </header>
                    <main className="flex flex-1 flex-col gap-6 p-4 md:p-6">{children}</main>
                </SidebarInset>
                <Toaster position="bottom-right" />
            </SidebarProvider>
        </TooltipProvider>
    );
}

function NavGroup({ label, items, url }: { label: string; items: NavItem[]; url: string }) {
    return (
        <SidebarGroup>
            <SidebarGroupLabel>{label}</SidebarGroupLabel>
            <SidebarGroupContent>
                <SidebarMenu>
                    {items
                        .filter((item) => item.visible !== false)
                        .map((item) => (
                            <SidebarMenuItem key={item.href}>
                                <SidebarMenuButton asChild isActive={url.startsWith(item.href)} tooltip={item.title}>
                                    <Link href={item.href} prefetch>
                                        <item.icon />
                                        <span>{item.title}</span>
                                    </Link>
                                </SidebarMenuButton>
                            </SidebarMenuItem>
                        ))}
                </SidebarMenu>
            </SidebarGroupContent>
        </SidebarGroup>
    );
}

function UserMenu({ name, email }: { name: string; email: string }) {
    const { appearance, toggle } = useAppearance();
    const initials = name
        .split(' ')
        .map((part) => part[0])
        .join('')
        .slice(0, 2)
        .toUpperCase();

    return (
        <SidebarMenu>
            <SidebarMenuItem>
                <DropdownMenu>
                    <DropdownMenuTrigger asChild>
                        <SidebarMenuButton size="lg">
                            <Avatar className="size-8 rounded-lg">
                                <AvatarFallback className="rounded-lg">{initials}</AvatarFallback>
                            </Avatar>
                            <div className="grid flex-1 text-left text-sm leading-tight">
                                <span className="truncate font-medium">{name}</span>
                                <span className="truncate text-xs text-muted-foreground">{email}</span>
                            </div>
                            <ChevronsUpDown className="ml-auto size-4" />
                        </SidebarMenuButton>
                    </DropdownMenuTrigger>
                    <DropdownMenuContent side="top" align="start" className="w-56">
                        <DropdownMenuLabel className="truncate">{email}</DropdownMenuLabel>
                        <DropdownMenuSeparator />
                        <DropdownMenuItem asChild>
                            <Link href="/settings/profile">
                                <UserIcon /> Profile
                            </Link>
                        </DropdownMenuItem>
                        <DropdownMenuItem onSelect={toggle}>
                            {appearance === 'dark' ? <Sun /> : <Moon />}
                            {appearance === 'dark' ? 'Light mode' : 'Dark mode'}
                        </DropdownMenuItem>
                        <DropdownMenuSeparator />
                        <DropdownMenuItem onSelect={() => router.delete('/logout')}>
                            <LogOut /> Log out
                        </DropdownMenuItem>
                    </DropdownMenuContent>
                </DropdownMenu>
            </SidebarMenuItem>
        </SidebarMenu>
    );
}

/** Shows the `toast` flash message, and the session `status`, as toasts. */
function useFlashToasts() {
    const page = usePage<SharedProps>();
    const flash = page.flash as Record<string, unknown> | undefined;
    const message = flash?.toast;
    const status = page.props.status;

    useEffect(() => {
        if (typeof message === 'string') toast.success(message);
    }, [message, page.url]);

    useEffect(() => {
        if (typeof status === 'string') toast(status);
    }, [status]);
}
