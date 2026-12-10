import { useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import Field, { SwitchField } from '@/components/field';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Input } from '@/components/ui/input';
import SettingsLayout from '@/layouts/settings-layout';

export interface InstanceSettings {
    max_dimension: number;
    max_upload_mb: number;
    dynamic_images: boolean;
    dynamic_local_root: string;
    dynamic_allow_private_urls: boolean;
}

export interface Props {
    settings: InstanceSettings;
}

export default function Instance({ settings }: Props) {
    const form = useForm<InstanceSettings>(settings);
    const number = (key: 'max_dimension' | 'max_upload_mb') => ({
        type: 'number',
        min: 1,
        value: form.data[key],
        onChange: (event: React.ChangeEvent<HTMLInputElement>) => form.setData(key, Number(event.target.value)),
    });

    function submit(event: FormEvent) {
        event.preventDefault();
        form.put('/settings/instance', { preserveScroll: true });
    }

    return (
        <SettingsLayout title="Instance">
            <form onSubmit={submit} className="flex flex-col gap-6">
                <p className="text-sm text-muted-foreground">
                    These settings apply to the whole server. Every organization works within them.
                </p>
                <Card>
                    <CardHeader>
                        <CardTitle>Limits</CardTitle>
                        <CardDescription>What one request may cost the server.</CardDescription>
                    </CardHeader>
                    <CardContent className="grid gap-4 sm:grid-cols-2">
                        <Field
                            id="max-dimension"
                            label="Largest output (pixels)"
                            error={form.errors.max_dimension}
                            hint="The largest width or height a transformation may produce."
                        >
                            <Input id="max-dimension" max={50000} {...number('max_dimension')} />
                        </Field>
                        <Field
                            id="max-upload"
                            label="Largest file (MB)"
                            error={form.errors.max_upload_mb}
                            hint="The most any organization may allow for uploads and fetched images."
                        >
                            <Input id="max-upload" {...number('max_upload_mb')} />
                        </Field>
                    </CardContent>
                </Card>
                <Card>
                    <CardHeader>
                        <CardTitle>Dynamic Image Transformation</CardTitle>
                        <CardDescription>
                            Signed URLs that fetch images from any S3 bucket the server's AWS credentials can read, a
                            public URL, or the local source directory.
                        </CardDescription>
                    </CardHeader>
                    <CardContent className="flex flex-col gap-4">
                        <SwitchField
                            id="dynamic-images"
                            label="Allow dynamic images"
                            description="Organizations can then turn them on in their general settings."
                            checked={form.data.dynamic_images}
                            onCheckedChange={(checked) => form.setData('dynamic_images', checked)}
                            error={form.errors.dynamic_images}
                        />
                        <Field
                            id="local-root"
                            label="Local source directory"
                            error={form.errors.dynamic_local_root}
                            hint="Local sources are read from this directory only, relative to the application or absolute. Every organization can read it."
                        >
                            <Input
                                id="local-root"
                                value={form.data.dynamic_local_root}
                                onChange={(event) => form.setData('dynamic_local_root', event.target.value)}
                            />
                        </Field>
                        <SwitchField
                            id="private-urls"
                            label="Allow private URLs"
                            description="Lets URL sources reach localhost and private networks. For development only: in production, anyone who can build a URL could make the server request its internal services."
                            checked={form.data.dynamic_allow_private_urls}
                            onCheckedChange={(checked) => form.setData('dynamic_allow_private_urls', checked)}
                            error={form.errors.dynamic_allow_private_urls}
                        />
                    </CardContent>
                </Card>
                <Button type="submit" disabled={form.processing} className="self-start">
                    Save
                </Button>
            </form>
        </SettingsLayout>
    );
}
