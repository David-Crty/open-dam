import { Link, router, useForm, usePage } from '@inertiajs/react';
import type { FormEvent } from 'react';

import ConfirmButton from '@/components/confirm-button';
import { CopyField } from '@/components/copy-button';
import Field, { SwitchField } from '@/components/field';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Input } from '@/components/ui/input';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import SettingsLayout from '@/layouts/settings-layout';
import type { SharedProps, Visibility } from '@/types';

export interface OrganizationSettings {
    default_visibility: Visibility;
    signed_transformations: boolean;
    max_upload_mb: number;
    trash_retention_days: number;
    dynamic_images: boolean;
    dynamic_images_path: string;
    dynamic_images_ttl_days: number;
}

export interface Props {
    /** The settings as saved, which may exceed what the instance currently allows. */
    settings: OrganizationSettings;
    /** What the instance allows every organization. */
    limits: { max_upload_mb: number; dynamic_images: boolean };
    /** What the organization's delivery URLs are signed with. */
    signing_secret: string;
}

export default function General({ settings, limits, signing_secret: signingSecret }: Props) {
    const auth = usePage<SharedProps>().props.auth!;
    const form = useForm<OrganizationSettings>(settings);
    const number = (key: 'max_upload_mb' | 'trash_retention_days' | 'dynamic_images_ttl_days') => ({
        type: 'number',
        min: 1,
        value: form.data[key],
        onChange: (event: React.ChangeEvent<HTMLInputElement>) => form.setData(key, Number(event.target.value)),
    });

    function submit(event: FormEvent) {
        event.preventDefault();
        form.put('/settings/general', { preserveScroll: true });
    }

    return (
        <SettingsLayout title="General">
            <div className="flex flex-col gap-6">
                <form onSubmit={submit} className="flex flex-col gap-6">
                    <p className="text-sm text-muted-foreground">These settings apply to {auth.organization.name}.</p>
                    <Card>
                        <CardHeader>
                            <CardTitle>Delivery</CardTitle>
                            <CardDescription>How the library's media URLs work.</CardDescription>
                        </CardHeader>
                        <CardContent className="flex flex-col gap-4">
                            <Field
                                id="default-visibility"
                                label="Default visibility"
                                error={form.errors.default_visibility}
                                hint="For new top-level folders, and for assets outside any folder."
                            >
                                <Select
                                    value={form.data.default_visibility}
                                    onValueChange={(value) => form.setData('default_visibility', value as Visibility)}
                                >
                                    <SelectTrigger id="default-visibility" className="w-full sm:w-64">
                                        <SelectValue />
                                    </SelectTrigger>
                                    <SelectContent>
                                        <SelectItem value="public">Public</SelectItem>
                                        <SelectItem value="private">Private (signed URLs only)</SelectItem>
                                    </SelectContent>
                                </Select>
                            </Field>
                            <SwitchField
                                id="signed-transformations"
                                label="Require signed transformations"
                                description="Public URLs with an ad-hoc transformation must be signed. Named presets always work."
                                checked={form.data.signed_transformations}
                                onCheckedChange={(checked) => form.setData('signed_transformations', checked)}
                                error={form.errors.signed_transformations}
                            />
                        </CardContent>
                    </Card>
                    <Card>
                        <CardHeader>
                            <CardTitle>Uploads and trash</CardTitle>
                        </CardHeader>
                        <CardContent className="grid gap-4 sm:grid-cols-2">
                            <Field
                                id="max-upload"
                                label="Largest upload (MB)"
                                error={form.errors.max_upload_mb}
                                hint={`The server allows up to ${limits.max_upload_mb} MB.`}
                            >
                                <Input id="max-upload" max={limits.max_upload_mb} {...number('max_upload_mb')} />
                            </Field>
                            <Field
                                id="trash-retention"
                                label="Keep trash for (days)"
                                error={form.errors.trash_retention_days}
                                hint="Trashed assets are deleted for good after this."
                            >
                                <Input id="trash-retention" max={3650} {...number('trash_retention_days')} />
                            </Field>
                        </CardContent>
                    </Card>
                    <Card>
                        <CardHeader>
                            <CardTitle>Dynamic images</CardTitle>
                            <CardDescription>
                                Signed URLs that transform images from S3 buckets, public URLs, or the server's source
                                directory.
                            </CardDescription>
                        </CardHeader>
                        <CardContent className="flex flex-col gap-4">
                            <SwitchField
                                id="dynamic-images"
                                label="Serve dynamic images"
                                description={
                                    limits.dynamic_images ? (
                                        'Members with the fetch-images permission can build these URLs.'
                                    ) : (
                                        <>
                                            Not allowed on this server.{' '}
                                            {auth.can.administer ? (
                                                <Link href="/settings/instance" className="underline">
                                                    Allow it in the instance settings.
                                                </Link>
                                            ) : (
                                                'A super admin can allow it.'
                                            )}
                                        </>
                                    )
                                }
                                checked={form.data.dynamic_images}
                                onCheckedChange={(checked) => form.setData('dynamic_images', checked)}
                                disabled={!limits.dynamic_images && !form.data.dynamic_images}
                                error={form.errors.dynamic_images}
                            />
                            <div className="grid gap-4 sm:grid-cols-2">
                                <Field
                                    id="dynamic-path"
                                    label="Folder"
                                    error={form.errors.dynamic_images_path}
                                    hint="Where results are saved in the default storage location."
                                >
                                    <Input
                                        id="dynamic-path"
                                        value={form.data.dynamic_images_path}
                                        onChange={(event) => form.setData('dynamic_images_path', event.target.value)}
                                    />
                                </Field>
                                <Field
                                    id="dynamic-ttl"
                                    label="Keep unused results for (days)"
                                    error={form.errors.dynamic_images_ttl_days}
                                    hint="They're rendered again when asked for."
                                >
                                    <Input id="dynamic-ttl" max={3650} {...number('dynamic_images_ttl_days')} />
                                </Field>
                            </div>
                        </CardContent>
                    </Card>
                    <Button type="submit" disabled={form.processing} className="self-start">
                        Save
                    </Button>
                </form>
                <Card>
                    <CardHeader>
                        <CardTitle>Signing secret</CardTitle>
                        <CardDescription>
                            Servers that build their own signed URLs, such as with an Open DAM SDK, sign them with this
                            secret. Keep it out of browsers and source code.
                        </CardDescription>
                    </CardHeader>
                    <CardContent className="flex flex-col gap-3 sm:flex-row sm:items-center">
                        <div className="min-w-0 flex-1">
                            <CopyField value={signingSecret} masked />
                        </div>
                        <ConfirmButton
                            trigger={
                                <Button type="button" variant="outline" size="sm" className="self-start sm:self-auto">
                                    Regenerate
                                </Button>
                            }
                            title="Regenerate the signing secret?"
                            description="URLs signed with the current secret stop working, including private asset and dynamic image URLs already shared or embedded elsewhere. Servers that sign URLs need the new one."
                            action="Regenerate"
                            onConfirm={() => router.post('/settings/signing-secret', {}, { preserveScroll: true })}
                        />
                    </CardContent>
                </Card>
            </div>
        </SettingsLayout>
    );
}
