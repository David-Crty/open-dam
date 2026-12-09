import { Form, router, usePage } from '@inertiajs/react';

import ConfirmButton from '@/components/confirm-button';
import { CopyField } from '@/components/copy-button';
import InputError from '@/components/input-error';
import { Alert, AlertDescription, AlertTitle } from '@/components/ui/alert';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Input } from '@/components/ui/input';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import SettingsLayout from '@/layouts/settings-layout';
import { formatDate, formatDateTime } from '@/lib/format';

interface ApiKey {
    id: number;
    user_id: number;
    name: string;
    prefix: string;
    last_used_at: string | null;
    created_at: string;
    updated_at: string;
}

export interface Props {
    keys: ApiKey[];
}

export default function ApiKeys({ keys }: Props) {
    const flash = usePage().flash as Record<string, unknown> | undefined;
    const created = typeof flash?.api_key === 'string' ? flash.api_key : null;
    const origin = typeof window === 'undefined' ? '' : window.location.origin;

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
                        Keys act as you, with your role. Send them as{' '}
                        <code className="text-xs">Authorization: Bearer odam_…</code>
                    </CardDescription>
                </CardHeader>
                <CardContent>
                    <Form action="/settings/api-keys" method="post" className="flex gap-2" resetOnSuccess>
                        {({ errors, processing }) => (
                            <div className="flex flex-1 flex-col gap-2">
                                <div className="flex gap-2">
                                    <Input name="name" placeholder="What is this key for?" required />
                                    <Button type="submit" disabled={processing}>
                                        Create key
                                    </Button>
                                </div>
                                <InputError message={errors.name} />
                            </div>
                        )}
                    </Form>
                </CardContent>
            </Card>
            {keys.length > 0 && (
                <div className="rounded-xl border">
                    <Table>
                        <TableHeader>
                            <TableRow>
                                <TableHead>Name</TableHead>
                                <TableHead>Key</TableHead>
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
