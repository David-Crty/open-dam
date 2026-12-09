import { Loader2 } from 'lucide-react';
import { useEffect, useMemo, useState } from 'react';

import { CopyField } from '@/components/copy-button';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { Switch } from '@/components/ui/switch';
import { postJson } from '@/lib/http';
import type { Asset, Preset } from '@/types';

interface Options {
    preset: string;
    width: string;
    height: string;
    crop: string;
    gravity: string;
    format: string;
    quality: string;
    grayscale: boolean;
    blur: string;
}

const NONE = 'none';
const initial: Options = {
    preset: NONE,
    width: '800',
    height: '',
    crop: 'limit',
    gravity: 'center',
    format: 'auto',
    quality: '80',
    grayscale: false,
    blur: '',
};

/** Builds the Cloudinary-style string for the chosen options, such as `c_fill,g_north,w_400`. */
export function buildTransformation(options: Options): string {
    const params: string[] = [];
    if (options.width || options.height) params.push(`c_${options.crop}`);
    if (
        (options.crop === 'fill' || options.crop === 'crop' || options.crop === 'pad') &&
        options.gravity !== 'center'
    ) {
        params.push(`g_${options.gravity}`);
    }
    if (options.width) params.push(`w_${options.width}`);
    if (options.height) params.push(`h_${options.height}`);
    if (options.grayscale) params.push('e_grayscale');
    if (options.blur) params.push(`e_blur:${options.blur}`);
    if (options.quality && options.quality !== '80') params.push(`q_${options.quality}`);
    if (options.format === 'auto') params.push('f_auto');

    return [options.preset !== NONE ? `t_${options.preset}` : '', params.join(',')].filter(Boolean).join('/');
}

export default function TransformationBuilder({ asset, presets }: { asset: Asset; presets: Preset[] }) {
    const [options, setOptions] = useState<Options>(initial);
    const [url, setUrl] = useState<string | null>(null);
    const [error, setError] = useState<string | null>(null);
    const [loading, setLoading] = useState(false);
    const transformation = useMemo(() => buildTransformation(options), [options]);
    const extension = options.format === 'auto' ? asset.extension : options.format;

    useEffect(() => {
        const timer = setTimeout(() => {
            setLoading(true);
            postJson<{ url: string }>(`/assets/${asset.id}/urls`, { transformation, extension })
                .then((result) => (setUrl(result.url), setError(null)))
                .catch((failure: Error) => setError(failure.message))
                .finally(() => setLoading(false));
        }, 300);
        return () => clearTimeout(timer);
    }, [asset.id, transformation, extension]);

    const set = <K extends keyof Options>(key: K, value: Options[K]) =>
        setOptions((current) => ({ ...current, [key]: value }));

    return (
        <div className="grid gap-6 lg:grid-cols-[minmax(0,1fr)_minmax(0,1.2fr)]">
            <div className="grid grid-cols-2 gap-4">
                <Field id="tb-preset" label="Preset" className="col-span-2">
                    <Select value={options.preset} onValueChange={(value) => set('preset', value)}>
                        <SelectTrigger id="tb-preset" className="w-full">
                            <SelectValue />
                        </SelectTrigger>
                        <SelectContent>
                            <SelectItem value={NONE}>No preset</SelectItem>
                            {presets.map((preset) => (
                                <SelectItem key={preset.id} value={preset.name}>
                                    {preset.name}
                                </SelectItem>
                            ))}
                        </SelectContent>
                    </Select>
                </Field>
                <Field id="tb-width" label="Width (px)">
                    <Input
                        id="tb-width"
                        inputMode="numeric"
                        value={options.width}
                        onChange={(e) => set('width', e.target.value.replace(/\D/g, ''))}
                    />
                </Field>
                <Field id="tb-height" label="Height (px)">
                    <Input
                        id="tb-height"
                        inputMode="numeric"
                        value={options.height}
                        onChange={(e) => set('height', e.target.value.replace(/\D/g, ''))}
                    />
                </Field>
                <Field id="tb-crop" label="Resize">
                    <Select value={options.crop} onValueChange={(value) => set('crop', value)}>
                        <SelectTrigger id="tb-crop" className="w-full">
                            <SelectValue />
                        </SelectTrigger>
                        <SelectContent>
                            <SelectItem value="limit">Limit (never enlarge)</SelectItem>
                            <SelectItem value="fit">Fit inside</SelectItem>
                            <SelectItem value="fill">Fill and crop</SelectItem>
                            <SelectItem value="pad">Pad</SelectItem>
                            <SelectItem value="scale">Stretch</SelectItem>
                            <SelectItem value="crop">Crop region</SelectItem>
                        </SelectContent>
                    </Select>
                </Field>
                <Field id="tb-gravity" label="Focus">
                    <Select value={options.gravity} onValueChange={(value) => set('gravity', value)}>
                        <SelectTrigger id="tb-gravity" className="w-full">
                            <SelectValue />
                        </SelectTrigger>
                        <SelectContent>
                            {[
                                'center',
                                'north',
                                'south',
                                'east',
                                'west',
                                'north_east',
                                'north_west',
                                'south_east',
                                'south_west',
                            ].map((gravity) => (
                                <SelectItem key={gravity} value={gravity}>
                                    {gravity.replace('_', ' ')}
                                </SelectItem>
                            ))}
                        </SelectContent>
                    </Select>
                </Field>
                <Field id="tb-format" label="Format">
                    <Select value={options.format} onValueChange={(value) => set('format', value)}>
                        <SelectTrigger id="tb-format" className="w-full">
                            <SelectValue />
                        </SelectTrigger>
                        <SelectContent>
                            <SelectItem value="auto">Automatic</SelectItem>
                            <SelectItem value="jpg">JPEG</SelectItem>
                            <SelectItem value="png">PNG</SelectItem>
                            <SelectItem value="webp">WebP (lossless)</SelectItem>
                            <SelectItem value="avif">AVIF</SelectItem>
                            <SelectItem value="gif">GIF</SelectItem>
                        </SelectContent>
                    </Select>
                </Field>
                <Field id="tb-quality" label="Quality">
                    <Input
                        id="tb-quality"
                        inputMode="numeric"
                        value={options.quality}
                        onChange={(e) => set('quality', e.target.value.replace(/\D/g, '').slice(0, 3))}
                    />
                </Field>
                <Field id="tb-blur" label="Blur (1–2000)">
                    <Input
                        id="tb-blur"
                        inputMode="numeric"
                        value={options.blur}
                        onChange={(e) => set('blur', e.target.value.replace(/\D/g, ''))}
                    />
                </Field>
                <div className="flex items-end gap-2 pb-1.5">
                    <Switch
                        id="grayscale"
                        checked={options.grayscale}
                        onCheckedChange={(checked) => set('grayscale', checked)}
                    />
                    <Label htmlFor="grayscale">Grayscale</Label>
                </div>
            </div>
            <div className="flex min-w-0 flex-col gap-3">
                <div className="flex aspect-video items-center justify-center overflow-hidden rounded-xl border bg-[repeating-conic-gradient(var(--muted)_0_25%,transparent_0_50%)] bg-[length:20px_20px]">
                    {loading && !url && <Loader2 className="size-6 animate-spin text-muted-foreground" />}
                    {url && !error && (
                        <img src={url} alt="Transformation preview" className="max-h-full max-w-full object-contain" />
                    )}
                    {error && <p className="p-4 text-sm text-destructive">{error}</p>}
                </div>
                <code className="truncate text-xs text-muted-foreground">{transformation || 'original'}</code>
                {url && <CopyField value={url} />}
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
    children: React.ReactNode;
}) {
    return (
        <div className={className}>
            <Label htmlFor={id} className="mb-1.5 block text-xs text-muted-foreground">
                {label}
            </Label>
            {children}
        </div>
    );
}
