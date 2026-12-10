import { Link, usePage } from '@inertiajs/react';
import { Power } from 'lucide-react';
import { type ReactNode, useState } from 'react';

import TransformationEditor from '@/components/transformation-editor';
import TransformationPreview from '@/components/transformation-preview';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { type TransformationUrl, useTransformationUrl } from '@/hooks/use-transformation-url';
import AppLayout from '@/layouts/app-layout';
import { type Step, toTransformationString } from '@/lib/transformations';
import type { SharedProps } from '@/types';

interface Location {
    id: number;
    name: string;
    description: string;
}

export interface Props {
    /** Whether this organization serves dynamic images, which needs the instance to allow them. */
    enabled: boolean;
    /** Whether the instance lets organizations turn dynamic images on. */
    allowed: boolean;
    /** The server directory local sources are read from. */
    local_root: string;
    /** The names of the organization's presets. */
    presets: string[];
    /** The organization's storage locations, read with their saved connection. */
    locations: Location[];
}

type SourceType = 'storage' | 's3' | 'url' | 'local';

interface SourceFields {
    source: SourceType;
    location_id: string;
    bucket: string;
    key: string;
    region: string;
    endpoint: string;
    url: string;
    path: string;
}

interface FetchUrls extends TransformationUrl {
    original: string;
    request: Record<string, unknown>;
}

const SOURCE_TYPES: { value: SourceType; label: string }[] = [
    { value: 'storage', label: 'Saved storage' },
    { value: 's3', label: 'S3 bucket' },
    { value: 'url', label: 'Public URL' },
    { value: 'local', label: 'Local file' },
];

/** The fields the server reads for a source type, leaving out empty optional ones. */
function sourceBody(fields: SourceFields): Record<string, string | number> | null {
    const { source, location_id, bucket, key, region, endpoint, url, path } = fields;
    const optional = Object.fromEntries(
        Object.entries({ region, endpoint }).filter(([, value]) => value.trim() !== ''),
    );

    if (source === 'storage') return location_id && path ? { source, location_id: Number(location_id), path } : null;
    if (source === 's3') return bucket && key ? { source, bucket, key, ...optional } : null;
    if (source === 'url') return url ? { source, url } : null;
    return path ? { source, path } : null;
}

export default function DynamicImagesIndex({ enabled, allowed, local_root, presets, locations }: Props) {
    return (
        <AppLayout header={<h1 className="text-sm font-medium">Dynamic images</h1>}>
            <div>
                <h1 className="text-xl font-semibold">Dynamic Image Transformation</h1>
                <p className="text-sm text-muted-foreground">
                    Resize and convert an image from an S3 bucket, a public URL, or the server's source directory,
                    without importing it. Each URL is signed, and its result is saved in your default storage.
                </p>
            </div>
            {enabled ? (
                <Workbench localRoot={local_root} presets={presets} locations={locations} />
            ) : (
                <div className="flex flex-col items-center gap-3 rounded-xl border border-dashed p-12 text-center">
                    <Power className="size-8 text-muted-foreground" />
                    <p className="max-w-md text-sm text-muted-foreground">
                        <TurnOnHint allowed={allowed} />
                    </p>
                </div>
            )}
        </AppLayout>
    );
}

/** Who can turn the feature on, linking to the settings page when that's the current user. */
function TurnOnHint({ allowed }: { allowed: boolean }) {
    const can = usePage<SharedProps>().props.auth?.can;

    if (!allowed) {
        return can?.administer ? (
            <>
                Dynamic Image Transformation isn't allowed on this server.{' '}
                <Link href="/settings/instance" className="underline">
                    Allow it in the instance settings
                </Link>
                , then turn it on for this organization.
            </>
        ) : (
            "Dynamic Image Transformation isn't allowed on this server. Ask a super admin to allow it."
        );
    }

    return can?.manage_settings ? (
        <>
            Dynamic Image Transformation is off for this organization.{' '}
            <Link href="/settings/general" className="underline">
                Turn it on in the general settings
            </Link>
            .
        </>
    ) : (
        'Dynamic Image Transformation is off for this organization. Ask an administrator to turn it on.'
    );
}

function Workbench({ localRoot, presets, locations }: { localRoot: string; presets: string[]; locations: Location[] }) {
    const [fields, setFields] = useState<SourceFields>({
        source: locations.length > 0 ? 'storage' : 's3',
        location_id: locations[0]?.id.toString() ?? '',
        bucket: '',
        key: '',
        region: '',
        endpoint: '',
        url: '',
        path: '',
    });
    const [steps, setSteps] = useState<Step[]>([{ crop: 'fill', width: 600, height: 400, format: 'auto' }]);
    const body = sourceBody(fields);
    const preview = useTransformationUrl<FetchUrls>(body ? '/dynamic-images/urls' : null, {
        ...body,
        transformation: toTransformationString(steps),
    });
    const set = (key: keyof SourceFields) => (event: React.ChangeEvent<HTMLInputElement>) =>
        setFields((current) => ({ ...current, [key]: event.target.value }));

    return (
        <div className="flex flex-col gap-6">
            <Card>
                <CardHeader>
                    <CardTitle>Source</CardTitle>
                    <CardDescription>
                        {fields.source === 'storage' &&
                            "A file in one of your organization's storage locations, read with the connection saved in Settings → Storage."}
                        {fields.source === 's3' &&
                            "Any bucket the server's AWS credentials can read, or an S3-compatible service through its endpoint."}
                        {fields.source === 'url' && 'An image on the public internet. Private addresses are refused.'}
                        {fields.source === 'local' && (
                            <>
                                A file under <code className="text-xs">{localRoot}</code> on the server.
                            </>
                        )}
                    </CardDescription>
                </CardHeader>
                <CardContent className="grid gap-4 sm:grid-cols-4">
                    <Field id="source-type" label="Type">
                        <Select
                            value={fields.source}
                            onValueChange={(value) =>
                                setFields((current) => ({ ...current, source: value as SourceType }))
                            }
                        >
                            <SelectTrigger id="source-type" className="w-full">
                                <SelectValue />
                            </SelectTrigger>
                            <SelectContent>
                                {SOURCE_TYPES.map((type) => (
                                    <SelectItem key={type.value} value={type.value}>
                                        {type.label}
                                    </SelectItem>
                                ))}
                            </SelectContent>
                        </Select>
                    </Field>
                    {fields.source === 'storage' && (
                        <>
                            <Field id="source-location" label="Location">
                                <Select
                                    value={fields.location_id}
                                    onValueChange={(value) =>
                                        setFields((current) => ({ ...current, location_id: value }))
                                    }
                                >
                                    <SelectTrigger id="source-location" className="w-full">
                                        <SelectValue placeholder="No storage location yet" />
                                    </SelectTrigger>
                                    <SelectContent>
                                        {locations.map((location) => (
                                            <SelectItem key={location.id} value={location.id.toString()}>
                                                {location.name} · {location.description}
                                            </SelectItem>
                                        ))}
                                    </SelectContent>
                                </Select>
                            </Field>
                            <Field id="source-storage-path" label="Path" className="sm:col-span-2">
                                <Input
                                    id="source-storage-path"
                                    className="font-mono"
                                    placeholder="photos/beach.jpg"
                                    value={fields.path}
                                    onChange={set('path')}
                                />
                            </Field>
                        </>
                    )}
                    {fields.source === 's3' && (
                        <>
                            <Field id="source-bucket" label="Bucket">
                                <Input id="source-bucket" value={fields.bucket} onChange={set('bucket')} />
                            </Field>
                            <Field id="source-key" label="Key" className="sm:col-span-2">
                                <Input
                                    id="source-key"
                                    className="font-mono"
                                    placeholder="photos/beach.jpg"
                                    value={fields.key}
                                    onChange={set('key')}
                                />
                            </Field>
                            <div className="hidden sm:block" />
                            <Field id="source-region" label="Region (optional)">
                                <Input
                                    id="source-region"
                                    placeholder="us-east-1"
                                    value={fields.region}
                                    onChange={set('region')}
                                />
                            </Field>
                            <Field id="source-endpoint" label="Endpoint (optional)" className="sm:col-span-2">
                                <Input
                                    id="source-endpoint"
                                    placeholder="https://<account>.r2.cloudflarestorage.com"
                                    value={fields.endpoint}
                                    onChange={set('endpoint')}
                                />
                            </Field>
                        </>
                    )}
                    {fields.source === 'url' && (
                        <Field id="source-url" label="URL" className="sm:col-span-3">
                            <Input
                                id="source-url"
                                type="url"
                                placeholder="https://example.com/images/hero.jpg"
                                value={fields.url}
                                onChange={set('url')}
                            />
                        </Field>
                    )}
                    {fields.source === 'local' && (
                        <Field id="source-path" label="Path" className="sm:col-span-3">
                            <Input
                                id="source-path"
                                className="font-mono"
                                placeholder="products/shoe.png"
                                value={fields.path}
                                onChange={set('path')}
                            />
                        </Field>
                    )}
                </CardContent>
            </Card>

            <div className="grid gap-6 xl:grid-cols-[minmax(0,1fr)_minmax(0,1fr)]">
                <TransformationEditor value={steps} onChange={setSteps} presets={presets} />
                <div className="flex flex-col gap-4 xl:sticky xl:top-4 xl:self-start">
                    {body ? (
                        <TransformationPreview {...preview} original={preview.result?.original} />
                    ) : (
                        <p className="rounded-xl border border-dashed p-8 text-center text-sm text-muted-foreground">
                            Choose an image to see it transformed.
                        </p>
                    )}
                    {body && preview.result && (
                        <div className="flex flex-col gap-1.5">
                            <p className="text-xs text-muted-foreground">
                                Source, encoded in the URL as base64url and covered by its signature
                            </p>
                            <pre className="overflow-x-auto rounded-lg bg-muted p-3 text-xs">
                                {JSON.stringify(preview.result.request, null, 2)}
                            </pre>
                        </div>
                    )}
                </div>
            </div>
        </div>
    );
}

function Field({
    id,
    label,
    className,
    children,
}: {
    id: string;
    label: string;
    className?: string;
    children: ReactNode;
}) {
    return (
        <div className={`flex min-w-0 flex-col gap-2 ${className ?? ''}`}>
            <Label htmlFor={id}>{label}</Label>
            {children}
        </div>
    );
}
