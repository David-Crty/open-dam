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
import type { RoleSummary, SharedProps } from '@/types';

interface Member {
    id: number;
    name: string;
    email: string;
    role: string | null;
}

interface Invitation {
    id: number;
    organization_id: number;
    email: string;
    role: string;
    invited_by: number | null;
    expires_at: string;
    accepted_at: string | null;
    created_at: string;
    updated_at: string;
}

const builtInDescriptions: Record<string, string> = {
    admin: 'Everything, including members and storage',
    editor: 'Upload, organize, transform, and share',
    viewer: 'Browse and download',
};

function describe(role: RoleSummary): string {
    if (role.built_in) return builtInDescriptions[role.name] ?? '';
    const count = role.permissions.length;
    return `Custom role with ${count} ${count === 1 ? 'permission' : 'permissions'}`;
}

export interface Props {
    members: Member[];
    invitations: Invitation[];
    roles: RoleSummary[];
}

export default function Members({ members, invitations, roles }: Props) {
    const page = usePage<SharedProps>();
    const auth = page.props.auth!;
    const flash = page.flash as Record<string, unknown> | undefined;
    const invitationUrl = typeof flash?.invitation_url === 'string' ? flash.invitation_url : null;
    const defaultRole = roles.some((role) => role.name === 'editor') ? 'editor' : roles[0]?.name;

    return (
        <SettingsLayout title="Members">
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
                    <CardTitle>Invite someone to {auth.organization.name}</CardTitle>
                    <CardDescription>
                        New people choose their name and password when they accept. People who already have an account
                        join right away.
                    </CardDescription>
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
                                    <InputError message={errors.email ?? errors.role} />
                                </div>
                                <Select name="role" defaultValue={defaultRole}>
                                    <SelectTrigger className="sm:w-40">
                                        <SelectValue />
                                    </SelectTrigger>
                                    <SelectContent>
                                        {roles.map((role) => (
                                            <SelectItem key={role.id} value={role.name}>
                                                {roleLabel(role.name)}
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
                            <li key={role.id}>
                                <strong className="text-foreground">{roleLabel(role.name)}:</strong> {describe(role)}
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
                            <TableHead className="w-44">Role</TableHead>
                            <TableHead />
                        </TableRow>
                    </TableHeader>
                    <TableBody>
                        {members.map((member) => (
                            <TableRow key={member.id}>
                                <TableCell>
                                    <p className="font-medium">
                                        {member.name}{' '}
                                        {member.id === auth.user.id && (
                                            <span className="text-muted-foreground">(you)</span>
                                        )}
                                    </p>
                                    <p className="text-xs text-muted-foreground">{member.email}</p>
                                </TableCell>
                                <TableCell>
                                    <Select
                                        value={member.role ?? undefined}
                                        disabled={member.id === auth.user.id}
                                        onValueChange={(role) =>
                                            router.patch(
                                                `/settings/members/${member.id}`,
                                                { role },
                                                { preserveScroll: true },
                                            )
                                        }
                                    >
                                        <SelectTrigger className="w-36">
                                            <SelectValue />
                                        </SelectTrigger>
                                        <SelectContent>
                                            {roles.map((role) => (
                                                <SelectItem key={role.id} value={role.name}>
                                                    {roleLabel(role.name)}
                                                </SelectItem>
                                            ))}
                                        </SelectContent>
                                    </Select>
                                </TableCell>
                                <TableCell className="text-right">
                                    {member.id !== auth.user.id && (
                                        <ConfirmButton
                                            trigger={
                                                <Button variant="ghost" size="sm">
                                                    Remove
                                                </Button>
                                            }
                                            title={`Remove ${member.name}?`}
                                            description={`They lose access to ${auth.organization.name} right away, and so do their API keys for it. If it's their only organization, their account is deleted. Their uploads stay in the library.`}
                                            action="Remove"
                                            onConfirm={() =>
                                                router.delete(`/settings/members/${member.id}`, {
                                                    preserveScroll: true,
                                                })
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
