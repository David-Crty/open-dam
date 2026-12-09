import { Form, router, usePage } from '@inertiajs/react';

import ConfirmButton from '@/components/confirm-button';
import { CopyField } from '@/components/copy-button';
import InputError from '@/components/input-error';
import { Alert, AlertDescription, AlertTitle } from '@/components/ui/alert';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Input } from '@/components/ui/input';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import SettingsLayout from '@/layouts/settings-layout';
import { formatDate, roleLabel } from '@/lib/format';
import type { Role, SharedProps } from '@/types';

interface TeamMember {
    id: number;
    name: string;
    email: string;
    role: Role;
    email_verified_at: string | null;
    created_at: string;
    updated_at: string;
}

interface Invitation {
    id: number;
    email: string;
    role: Role;
    invited_by: number | null;
    expires_at: string;
    accepted_at: string | null;
    created_at: string;
    updated_at: string;
}

const roles: { value: Role; description: string }[] = [
    { value: 'admin', description: 'Everything, including the team and storage' },
    { value: 'editor', description: 'Upload, organize, transform, and share' },
    { value: 'viewer', description: 'Browse and download' },
];

export interface Props {
    users: TeamMember[];
    invitations: Invitation[];
}

export default function Users({ users, invitations }: Props) {
    const page = usePage<SharedProps>();
    const me = page.props.auth!.user;
    const flash = page.flash as Record<string, unknown> | undefined;
    const invitationUrl = typeof flash?.invitation_url === 'string' ? flash.invitation_url : null;

    return (
        <SettingsLayout title="Team">
            {invitationUrl && (
                <Alert>
                    <AlertTitle>Invitation sent</AlertTitle>
                    <AlertDescription className="flex flex-col gap-2">
                        <span>If email isn't set up, send them this link yourself. It works for 7 days.</span>
                        <CopyField value={invitationUrl} />
                    </AlertDescription>
                </Alert>
            )}
            <Card>
                <CardHeader>
                    <CardTitle>Invite someone</CardTitle>
                    <CardDescription>They choose their name and password when they accept.</CardDescription>
                </CardHeader>
                <CardContent>
                    <Form
                        action="/settings/invitations"
                        method="post"
                        resetOnSuccess
                        className="flex flex-col gap-2 sm:flex-row"
                    >
                        {({ errors, processing }) => (
                            <>
                                <div className="flex flex-1 flex-col gap-1">
                                    <Input name="email" type="email" placeholder="name@company.com" required />
                                    <InputError message={errors.email} />
                                </div>
                                <Select name="role" defaultValue="editor">
                                    <SelectTrigger className="sm:w-36">
                                        <SelectValue />
                                    </SelectTrigger>
                                    <SelectContent>
                                        {roles.map((role) => (
                                            <SelectItem key={role.value} value={role.value}>
                                                {roleLabel(role.value)}
                                            </SelectItem>
                                        ))}
                                    </SelectContent>
                                </Select>
                                <Button type="submit" disabled={processing}>
                                    Send invitation
                                </Button>
                            </>
                        )}
                    </Form>
                    <ul className="mt-4 grid gap-1 text-xs text-muted-foreground sm:grid-cols-3">
                        {roles.map((role) => (
                            <li key={role.value}>
                                <strong className="text-foreground">{roleLabel(role.value)}:</strong> {role.description}
                            </li>
                        ))}
                    </ul>
                </CardContent>
            </Card>

            <div className="rounded-xl border">
                <Table>
                    <TableHeader>
                        <TableRow>
                            <TableHead>Person</TableHead>
                            <TableHead className="w-40">Role</TableHead>
                            <TableHead />
                        </TableRow>
                    </TableHeader>
                    <TableBody>
                        {users.map((user) => (
                            <TableRow key={user.id}>
                                <TableCell>
                                    <p className="font-medium">
                                        {user.name}{' '}
                                        {user.id === me.id && <span className="text-muted-foreground">(you)</span>}
                                    </p>
                                    <p className="text-xs text-muted-foreground">{user.email}</p>
                                </TableCell>
                                <TableCell>
                                    <Select
                                        value={user.role}
                                        disabled={user.id === me.id}
                                        onValueChange={(role) =>
                                            router.patch(
                                                `/settings/users/${user.id}`,
                                                { role },
                                                { preserveScroll: true },
                                            )
                                        }
                                    >
                                        <SelectTrigger className="w-32">
                                            <SelectValue />
                                        </SelectTrigger>
                                        <SelectContent>
                                            {roles.map((role) => (
                                                <SelectItem key={role.value} value={role.value}>
                                                    {roleLabel(role.value)}
                                                </SelectItem>
                                            ))}
                                        </SelectContent>
                                    </Select>
                                </TableCell>
                                <TableCell className="text-right">
                                    {user.id !== me.id && (
                                        <ConfirmButton
                                            trigger={
                                                <Button variant="ghost" size="sm">
                                                    Remove
                                                </Button>
                                            }
                                            title={`Remove ${user.name}?`}
                                            description="They lose access right away. Their uploads stay in the library."
                                            action="Remove"
                                            onConfirm={() =>
                                                router.delete(`/settings/users/${user.id}`, { preserveScroll: true })
                                            }
                                        />
                                    )}
                                </TableCell>
                            </TableRow>
                        ))}
                        {invitations.map((invitation) => (
                            <TableRow key={`invitation-${invitation.id}`}>
                                <TableCell>
                                    <p className="font-medium">{invitation.email}</p>
                                    <p className="text-xs text-muted-foreground">
                                        Invited · expires {formatDate(invitation.expires_at)}
                                    </p>
                                </TableCell>
                                <TableCell>
                                    <Badge variant="outline">{roleLabel(invitation.role)}</Badge>
                                </TableCell>
                                <TableCell className="text-right">
                                    <Button
                                        variant="ghost"
                                        size="sm"
                                        onClick={() =>
                                            router.delete(`/settings/invitations/${invitation.id}`, {
                                                preserveScroll: true,
                                            })
                                        }
                                    >
                                        Cancel invitation
                                    </Button>
                                </TableCell>
                            </TableRow>
                        ))}
                    </TableBody>
                </Table>
            </div>
        </SettingsLayout>
    );
}
