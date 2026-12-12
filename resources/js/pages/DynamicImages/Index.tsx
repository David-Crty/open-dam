import { Link, usePage } from '@inertiajs/react';
import { ChevronRight, Cloud, Database, Globe, HardDrive, ImageIcon, type LucideIcon, Power } from 'lucide-react';
import { type ReactNode, useState } from 'react';

import { Code, CodeBlock } from '@/components/code';
import EmptyState from '@/components/empty-state';
import PageHeader from '@/components/page-header';
import TransformationEditor from '@/components/transformation-editor';
import TransformationPreview from '@/components/transformation-preview';
import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card';
import { Collapsible, CollapsibleContent, CollapsibleTrigger } from '@/components/ui/collapsible';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { Tabs, TabsContent, TabsList, TabsTrigger } from '@/components/ui/tabs';
import { type TransformationUrl, useTransformationUrl } from '@/hooks/use-transformation-url';
import AppLayout from '@/layouts/app-layout';
import { type Step, toTransformationString } from '@/lib/transformations';
import { cn } from '@/lib/utils';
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

const SOURCE_TYPES: { value: SourceType; label: string; icon: LucideIcon }[] = [
    { value: 'storage', label: 'Saved storage', icon: Database },
    { value: 's3', label: 'S3 bucket', icon: Cloud },
    { value: 'url', label: 'Public URL', icon: Globe },
    { value: 'local', label: 'Local file', icon: HardDrive },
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
        <AppLayout title="Dynamic images">
            <PageHeader
                title="Dynamic Image Transformation"
                description="Resize and convert an image from an S3 bucket, a public URL, or the server's source directory, without importing it. Each URL is signed, and its result is saved in your default storage."
            />
            {enabled ? (
                <Workbench localRoot={local_root} presets={presets} locations={locations} />
            ) : (
                <EmptyState icon={Power}>
                    <TurnOnHint allowed={allowed} />
                </EmptyState>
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
        <div className="grid items-start gap-6 xl:grid-cols-[minmax(0,1fr)_minmax(0,1fr)]">
            <div className="flex min-w-0 flex-col gap-6">
                <Card>
                    <CardHeader>
                        <CardTitle>Source</CardTitle>
                    </CardHeader>
                    <CardContent>
                        <Tabs
                            value={fields.source}
                            onValueChange={(value) =>
                                setFields((current) => ({ ...current, source: value as SourceType }))
                            }
                            className="gap-4"
                        >
                            <TabsList className="h-auto w-full flex-wrap">
                                {SOURCE_TYPES.map(({ value, label, icon: Icon }) => (
                                    <TabsTrigger key={value} value={value} className="py-1.5">
                                        <Icon /> {label}
                                    </TabsTrigger>
                                ))}
                            </TabsList>
                            <SourceTab
                                value="storage"
                                description="A file in one of your organization's storage locations, read with the connection saved in Settings → Storage."
                            >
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
                                <Field id="source-storage-path" label="Path">
                                    <Input
                                        id="source-storage-path"
                                        className="font-mono"
                                        placeholder="photos/beach.jpg"
                                        value={fields.path}
                                        onChange={set('path')}
                                    />
                                </Field>
                            </SourceTab>
                            <SourceTab
                                value="s3"
                                description="Any bucket the server's AWS credentials can read, or an S3-compatible service through its endpoint."
                            >
                                <Field id="source-bucket" label="Bucket">
                                    <Input id="source-bucket" value={fields.bucket} onChange={set('bucket')} />
                                </Field>
                                <Field id="source-key" label="Key">
                                    <Input
                                        id="source-key"
                                        className="font-mono"
                                        placeholder="photos/beach.jpg"
                                        value={fields.key}
                                        onChange={set('key')}
                                    />
                                </Field>
                                <Field id="source-region" label="Region (optional)">
                                    <Input
                                        id="source-region"
                                        placeholder="us-east-1"
                                        value={fields.region}
                                        onChange={set('region')}
                                    />
                                </Field>
                                <Field id="source-endpoint" label="Endpoint (optional)">
                                    <Input
                                        id="source-endpoint"
                                        placeholder="https://<account>.r2.cloudflarestorage.com"
                                        value={fields.endpoint}
                                        onChange={set('endpoint')}
                                    />
                                </Field>
                            </SourceTab>
                            <SourceTab
                                value="url"
                                description="An image on the public internet. Private addresses are refused."
                            >
                                <Field id="source-url" label="URL" className="sm:col-span-2">
                                    <Input
                                        id="source-url"
                                        type="url"
                                        placeholder="https://example.com/images/hero.jpg"
                                        value={fields.url}
                                        onChange={set('url')}
                                    />
                                </Field>
                            </SourceTab>
                            <SourceTab
                                value="local"
                                description={
                                    <>
                                        A file under <Code>{localRoot}</Code> on the server.
                                    </>
                                }
                            >
                                <Field id="source-path" label="Path" className="sm:col-span-2">
                                    <Input
                                        id="source-path"
                                        className="font-mono"
                                        placeholder="products/shoe.png"
                                        value={fields.path}
                                        onChange={set('path')}
                                    />
                                </Field>
                            </SourceTab>
                        </Tabs>
                    </CardContent>
                </Card>
                <TransformationEditor value={steps} onChange={setSteps} presets={presets} />
            </div>

            <div className="flex min-w-0 flex-col gap-4 xl:sticky xl:top-4">
                {body ? (
                    <>
                        <TransformationPreview {...preview} original={preview.result?.original} />
                        {preview.result && <SignedSource request={preview.result.request} />}
                    </>
                ) : (
                    <EmptyState icon={ImageIcon} title="No image yet" className="xl:min-h-96">
                        Choose an image to see it transformed.
                    </EmptyState>
                )}
            </div>
        </div>
    );
}

function SourceTab({
    value,
    description,
    children,
}: {
    value: SourceType;
    description: ReactNode;
    children: ReactNode;
}) {
    return (
        <TabsContent value={value} className="flex flex-col gap-4">
            <p className="text-sm text-muted-foreground">{description}</p>
            <div className="grid gap-4 sm:grid-cols-2">{children}</div>
        </TabsContent>
    );
}

/** The source as the URL carries it, for checking what a signature covers. */
function SignedSource({ request }: { request: Record<string, unknown> }) {
    return (
        <Collapsible className="flex flex-col gap-2">
            <CollapsibleTrigger className="group/source flex w-fit items-center gap-1.5 rounded-md text-xs text-muted-foreground outline-none hover:text-foreground focus-visible:ring-3 focus-visible:ring-ring/50">
                <ChevronRight className="size-3.5 transition-transform duration-200 ease-out group-data-[state=open]/source:rotate-90" />
                Signed source
            </CollapsibleTrigger>
            <CollapsibleContent className="flex flex-col gap-1.5">
                <p className="text-xs text-muted-foreground">
                    Encoded in the URL as base64url and covered by its signature.
                </p>
                <CodeBlock>{JSON.stringify(request, null, 2)}</CodeBlock>
            </CollapsibleContent>
        </Collapsible>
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
        <div className={cn('flex min-w-0 flex-col gap-2', className)}>
            <Label htmlFor={id}>{label}</Label>
            {children}
        </div>
    );
}
