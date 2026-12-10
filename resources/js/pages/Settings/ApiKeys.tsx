import { router, useForm, usePage } from '@inertiajs/react';
import type { FormEvent } from 'react';

import ConfirmButton from '@/components/confirm-button';
import { CopyField } from '@/components/copy-button';
import InputError from '@/components/input-error';
import PermissionPicker from '@/components/permission-picker';
import { Alert, AlertDescription, AlertTitle } from '@/components/ui/alert';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { Switch } from '@/components/ui/switch';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import SettingsLayout from '@/layouts/settings-layout';
import { formatDate, formatDateTime } from '@/lib/format';
import type { Permission, PermissionInfo, SharedProps } from '@/types';

interface ApiKey {
    id: number;
    user_id: number;
    organization_id: number;
    name: string;
    prefix: string;
    scopes: Permission[] | null;
    last_used_at: string | null;
    created_at: string;
    updated_at: string;
}

export interface Props {
    keys: ApiKey[];
    permissions: PermissionInfo[];
    granted: Permission[];
}

export default function ApiKeys({ keys, permissions, granted }: Props) {
    const page = usePage<SharedProps>();
    const flash = page.flash as Record<string, unknown> | undefined;
    const created = typeof flash?.api_key === 'string' ? flash.api_key : null;
    const origin = typeof window === 'undefined' ? '' : window.location.origin;
    const organization = page.props.auth?.organization.name;
    const label = (name: Permission) => permissions.find((permission) => permission.name === name)?.label ?? name;
    const form = useForm({ name: '', full_access: true, scopes: [] as Permission[] });

    function submit(event: FormEvent) {
        event.preventDefault();
        form.transform((data) => (data.full_access ? { name: data.name, full_access: true } : { ...data }));
        form.post('/settings/api-keys', { onSuccess: () => form.reset() });
    }

    return (
        <SettingsLayout title="API keys">
            {created && (
                <Alert>
                    <AlertTitle>Copy your new key now</AlertTitle>
                    <AlertDescription className="flex flex-col gap-2">
                        <span>It won't be shown again.</span>
                        <CopyField value={created} />
                    </AlertDescription>
                </Alert>
            )}
            <Card>
                <CardHeader>
                    <CardTitle>Create a key</CardTitle>
                    <CardDescription>
                        Keys act as you in {organization}, and never do more than your role there allows. Send them as{' '}
                        <code className="text-xs">Authorization: Bearer odam_…</code>
                    </CardDescription>
                </CardHeader>
                <CardContent>
                    <form onSubmit={submit} className="flex flex-col gap-4">
                        <div className="flex flex-col gap-2">
                            <div className="flex gap-2">
                                <Input
                                    aria-label="Name"
                                    value={form.data.name}
                                    onChange={(event) => form.setData('name', event.target.value)}
                                    placeholder="What is this key for?"
                                    required
                                />
                                <Button type="submit" disabled={form.processing}>
                                    Create key
                                </Button>
                            </div>
                            <InputError message={form.errors.name} />
                        </div>
                        <div className="flex items-center gap-3">
                            <Switch
                                id="full-access"
                                checked={form.data.full_access}
                                onCheckedChange={(checked) => form.setData('full_access', checked)}
                            />
                            <Label htmlFor="full-access">Full access: everything your role allows</Label>
                        </div>
                        {!form.data.full_access && (
                            <PermissionPicker
                                idPrefix="scope"
                                permissions={permissions}
                                available={granted}
                                value={form.data.scopes}
                                onChange={(scopes) => form.setData('scopes', scopes)}
                            />
                        )}
                        <InputError message={form.errors.scopes} />
                    </form>
                </CardContent>
            </Card>
            {keys.length > 0 && (
                <div className="rounded-xl border">
                    <Table>
                        <TableHeader>
                            <TableRow>
                                <TableHead>Name</TableHead>
                                <TableHead>Key</TableHead>
                                <TableHead>Access</TableHead>
                                <TableHead>Last used</TableHead>
                                <TableHead />
                            </TableRow>
                        </TableHeader>
                        <TableBody>
                            {keys.map((key) => (
                                <TableRow key={key.id}>
                                    <TableCell>
                                        <p className="font-medium">{key.name}</p>
                                        <p className="text-xs text-muted-foreground">
                                            Created {formatDate(key.created_at)}
                                        </p>
                                    </TableCell>
                                    <TableCell className="font-mono text-xs">{key.prefix}…</TableCell>
                                    <TableCell>
                                        <div className="flex flex-wrap gap-1">
                                            {key.scopes === null ? (
                                                <Badge variant="secondary">Full access</Badge>
                                            ) : (
                                                key.scopes.map((scope) => (
                                                    <Badge key={scope} variant="outline">
                                                        {label(scope)}
                                                    </Badge>
                                                ))
                                            )}
                                        </div>
                                    </TableCell>
                                    <TableCell className="text-sm">
                                        {key.last_used_at ? formatDateTime(key.last_used_at) : 'Never'}
                                    </TableCell>
                                    <TableCell className="text-right">
                                        <ConfirmButton
                                            trigger={
                                                <Button variant="ghost" size="sm">
                                                    Revoke
                                                </Button>
                                            }
                                            title={`Revoke “${key.name}”?`}
                                            description="Requests using this key will be rejected."
                                            action="Revoke key"
                                            onConfirm={() => router.delete(`/settings/api-keys/${key.id}`)}
                                        />
                                    </TableCell>
                                </TableRow>
                            ))}
                        </TableBody>
                    </Table>
                </div>
            )}
            <Card>
                <CardHeader>
                    <CardTitle>Quick start</CardTitle>
                </CardHeader>
                <CardContent>
                    <pre className="overflow-x-auto rounded-lg bg-muted p-3 text-xs">{`# Upload a file
curl -H "Authorization: Bearer $KEY" -F file=@photo.jpg -F tags[]=campaign ${origin}/api/v1/assets

# List assets, filtered by tag
curl -H "Authorization: Bearer $KEY" "${origin}/api/v1/assets?tag=campaign"`}</pre>
                </CardContent>
            </Card>
        </SettingsLayout>
    );
}
