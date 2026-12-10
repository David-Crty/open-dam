import { router, useForm, usePage } from '@inertiajs/react';
import { Cloud, HardDrive, Plus } from 'lucide-react';
import { type FormEvent, type ReactNode, useState } from 'react';

import ConfirmButton from '@/components/confirm-button';
import InputError from '@/components/input-error';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import {
    Dialog,
    DialogContent,
    DialogDescription,
    DialogFooter,
    DialogHeader,
    DialogTitle,
    DialogTrigger,
} from '@/components/ui/dialog';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { Switch } from '@/components/ui/switch';
import SettingsLayout from '@/layouts/settings-layout';
import type { SharedProps } from '@/types';

type Driver = 'local' | 's3';

interface Location {
    id: number;
    name: string;
    driver: Driver;
    settings: {
        root?: string | null;
        bucket?: string | null;
        region?: string | null;
        endpoint?: string | null;
        path_style?: boolean;
    };
    is_default: boolean;
    assets_count: number;
    access_key_id: string | null;
}

export interface Props {
    locations: Location[];
}

export default function Storage({ locations }: Props) {
    const errors = usePage().props.errors as Record<string, string> | undefined;

    return (
        <SettingsLayout title="Storage">
            <div className="flex flex-wrap items-center gap-3">
                <p className="min-w-0 flex-1 text-sm text-muted-foreground">
                    New uploads go to the default location. Existing assets stay where they were stored.
                </p>
                <LocationDialog
                    trigger={
                        <Button>
                            <Plus /> Add location
                        </Button>
                    }
                />
            </div>
            <InputError message={errors?.location} />
            <div className="flex flex-col gap-4">
                {locations.map((location) => (
                    <Card key={location.id}>
                        <CardHeader className="flex flex-row items-start gap-3">
                            {location.driver === 's3' ? (
                                <Cloud className="mt-0.5 size-5 text-muted-foreground" />
                            ) : (
                                <HardDrive className="mt-0.5 size-5 text-muted-foreground" />
                            )}
                            <div className="min-w-0 flex-1">
                                <CardTitle className="flex items-center gap-2">
                                    {location.name}
                                    {location.is_default && <Badge>Default</Badge>}
                                </CardTitle>
                                <CardDescription className="truncate">
                                    {location.driver === 's3'
                                        ? `S3 · ${location.settings.bucket} · ${location.settings.region ?? 'us-east-1'}${location.settings.endpoint ? ` · ${location.settings.endpoint}` : ''}`
                                        : `Local disk · ${location.settings.root}`}
                                </CardDescription>
                            </div>
                        </CardHeader>
                        <CardContent className="flex flex-wrap items-center gap-2">
                            <span className="flex-1 text-sm text-muted-foreground">
                                {location.assets_count} {location.assets_count === 1 ? 'asset' : 'assets'}
                            </span>
                            <LocationDialog
                                location={location}
                                trigger={
                                    <Button variant="outline" size="sm">
                                        Edit
                                    </Button>
                                }
                            />
                            {!location.is_default && location.assets_count === 0 && (
                                <ConfirmButton
                                    trigger={
                                        <Button variant="ghost" size="sm">
                                            Delete
                                        </Button>
                                    }
                                    title={`Delete ${location.name}?`}
                                    description="Open DAM stops using this location. Files already in it are left untouched."
                                    action="Delete"
                                    onConfirm={() => router.delete(`/settings/storage-locations/${location.id}`)}
                                />
                            )}
                        </CardContent>
                    </Card>
                ))}
            </div>
        </SettingsLayout>
    );
}

function LocationDialog({ location, trigger }: { location?: Location; trigger: ReactNode }) {
    const superAdmin = usePage<SharedProps>().props.auth?.user.is_super_admin ?? false;
    const [open, setOpen] = useState(false);
    const form = useForm({
        name: location?.name ?? '',
        driver: location?.driver ?? ('s3' as Driver),
        root: location?.settings.root ?? 'storage/app/assets',
        bucket: location?.settings.bucket ?? '',
        region: location?.settings.region ?? 'us-east-1',
        endpoint: location?.settings.endpoint ?? '',
        path_style: location?.settings.path_style ?? false,
        access_key_id: location?.access_key_id ?? '',
        secret_access_key: '',
        is_default: location?.is_default ?? false,
    });

    function submit(event: FormEvent) {
        event.preventDefault();
        const options = { preserveScroll: true, onSuccess: () => setOpen(false) };
        if (location) form.put(`/settings/storage-locations/${location.id}`, options);
        else form.post('/settings/storage-locations', options);
    }

    const s3 = form.data.driver === 's3';

    return (
        <Dialog open={open} onOpenChange={setOpen}>
            <DialogTrigger asChild>{trigger}</DialogTrigger>
            <DialogContent className="sm:max-w-lg">
                <form onSubmit={submit} className="flex flex-col gap-4">
                    <DialogHeader>
                        <DialogTitle>{location ? 'Edit storage location' : 'Add storage location'}</DialogTitle>
                        <DialogDescription>
                            Open DAM writes a small test file to check the location before saving it.
                        </DialogDescription>
                    </DialogHeader>
                    <div className="grid grid-cols-2 gap-4">
                        <Field id="location-name" label="Name" error={form.errors.name} className="col-span-2">
                            <Input
                                id="location-name"
                                value={form.data.name}
                                onChange={(e) => form.setData('name', e.target.value)}
                                required
                            />
                        </Field>
                        <Field id="location-driver" label="Driver" error={form.errors.driver} className="col-span-2">
                            <Select
                                value={form.data.driver}
                                onValueChange={(value) => form.setData('driver', value as Driver)}
                            >
                                <SelectTrigger id="location-driver" className="w-full">
                                    <SelectValue />
                                </SelectTrigger>
                                <SelectContent>
                                    <SelectItem value="s3">S3-compatible (AWS, R2, MinIO, RustFS…)</SelectItem>
                                    <SelectItem value="local" disabled={!superAdmin && location?.driver !== 'local'}>
                                        Local disk{superAdmin ? '' : ' (super admins only)'}
                                    </SelectItem>
                                </SelectContent>
                            </Select>
                        </Field>
                        {s3 ? (
                            <>
                                <Field id="location-bucket" label="Bucket" error={form.errors.bucket}>
                                    <Input
                                        id="location-bucket"
                                        value={form.data.bucket}
                                        onChange={(e) => form.setData('bucket', e.target.value)}
                                    />
                                </Field>
                                <Field id="location-region" label="Region" error={form.errors.region}>
                                    <Input
                                        id="location-region"
                                        value={form.data.region}
                                        onChange={(e) => form.setData('region', e.target.value)}
                                    />
                                </Field>
                                <Field
                                    id="location-endpoint"
                                    label="Endpoint (optional)"
                                    error={form.errors.endpoint}
                                    className="col-span-2"
                                >
                                    <Input
                                        id="location-endpoint"
                                        placeholder="https://<account>.r2.cloudflarestorage.com"
                                        value={form.data.endpoint}
                                        onChange={(e) => form.setData('endpoint', e.target.value)}
                                    />
                                </Field>
                                <Field id="location-access-key" label="Access key ID" error={form.errors.access_key_id}>
                                    <Input
                                        id="location-access-key"
                                        value={form.data.access_key_id}
                                        onChange={(e) => form.setData('access_key_id', e.target.value)}
                                    />
                                </Field>
                                <Field
                                    id="location-secret"
                                    label="Secret access key"
                                    error={form.errors.secret_access_key}
                                >
                                    <Input
                                        id="location-secret"
                                        type="password"
                                        autoComplete="off"
                                        placeholder={location ? 'Unchanged' : ''}
                                        value={form.data.secret_access_key}
                                        onChange={(e) => form.setData('secret_access_key', e.target.value)}
                                    />
                                </Field>
                                <div className="col-span-2 flex items-center gap-2">
                                    <Switch
                                        id="path-style"
                                        checked={form.data.path_style}
                                        onCheckedChange={(checked) => form.setData('path_style', checked)}
                                    />
                                    <Label htmlFor="path-style">Path-style URLs (MinIO, RustFS)</Label>
                                </div>
                            </>
                        ) : (
                            <Field id="location-root" label="Directory" error={form.errors.root} className="col-span-2">
                                <Input
                                    id="location-root"
                                    value={form.data.root}
                                    onChange={(e) => form.setData('root', e.target.value)}
                                    disabled={!superAdmin}
                                />
                                <p className="text-xs text-muted-foreground">
                                    {superAdmin
                                        ? 'Relative to the application, or an absolute path.'
                                        : 'Only super admins can change where local storage lives.'}
                                </p>
                            </Field>
                        )}
                        <div className="col-span-2 flex items-center gap-2">
                            <Switch
                                id="is-default"
                                checked={form.data.is_default}
                                onCheckedChange={(checked) => form.setData('is_default', checked)}
                            />
                            <Label htmlFor="is-default">Use for new uploads</Label>
                        </div>
                    </div>
                    <DialogFooter>
                        <Button type="submit" disabled={form.processing}>
                            {form.processing ? 'Checking…' : 'Save'}
                        </Button>
                    </DialogFooter>
                </form>
            </DialogContent>
        </Dialog>
    );
}

function Field({
    id,
    label,
    error,
    className,
    children,
}: {
    id: string;
    label: string;
    error?: string;
    className?: string;
    children: ReactNode;
}) {
    return (
        <div className={`flex flex-col gap-2 ${className ?? ''}`}>
            <Label htmlFor={id}>{label}</Label>
            {children}
            <InputError message={error} />
        </div>
    );
}
