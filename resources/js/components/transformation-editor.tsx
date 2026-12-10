import { Plus, X } from 'lucide-react';
import { type ReactNode, useEffect, useId, useRef, useState } from 'react';

import InputError from '@/components/input-error';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { Switch } from '@/components/ui/switch';
import { Tabs, TabsContent, TabsList, TabsTrigger } from '@/components/ui/tabs';
import { postJson } from '@/lib/http';
import {
    ADJUSTMENTS,
    ANGLES,
    ASPECT_RATIOS,
    CROP_MODES,
    DPRS,
    type EffectName,
    FOCUSED_CROPS,
    FORMATS,
    GRAVITIES,
    isPresetStep,
    MAX_STEPS,
    type Operations,
    type Step,
    toTransformationString,
    TOGGLES,
} from '@/lib/transformations';
import { cn } from '@/lib/utils';

const NONE = 'none';

export interface TransformationEditorProps {
    value: Step[];
    onChange: (steps: Step[]) => void;
    /** Preset names a step may use. Leave out where presets aren't allowed, such as in a preset itself. */
    presets?: string[];
    /** A server error about the transformation as a whole. */
    error?: string;
}

type Mode = 'preset' | 'custom' | 'text';

const startsWithPreset = (steps: Step[]) => steps[0] !== undefined && isPresetStep(steps[0]);

/**
 * Edits a chain of transformation steps: a preset with optional adjustments after it, custom steps,
 * or the raw string. The same editor serves the asset page, presets, and Dynamic Image
 * Transformation, so every place offers the same parameters.
 */
export default function TransformationEditor({ value, onChange, presets, error }: TransformationEditorProps) {
    const offersPresets = presets !== undefined && presets.length > 0;
    const [mode, setMode] = useState<Mode>(offersPresets && startsWithPreset(value) ? 'preset' : 'custom');
    const [text, setText] = useState('');
    const [textError, setTextError] = useState<string | null>(null);
    const synced = useRef('');
    const latestOnChange = useRef(onChange);
    const remembered = useRef<{ preset: Step[] | null; custom: Step[] | null }>({ preset: null, custom: null });

    useEffect(() => {
        latestOnChange.current = onChange;
    }, [onChange]);

    function switchMode(next: string) {
        if (next === 'text') {
            synced.current = toTransformationString(value);
            setText(synced.current);
            setTextError(null);
        } else if (next === 'preset' && !startsWithPreset(value)) {
            remembered.current.custom = value;
            onChange(remembered.current.preset ?? [{ preset: presets![0]! }]);
        } else if (next === 'custom' && offersPresets && startsWithPreset(value)) {
            remembered.current.preset = value;
            onChange(remembered.current.custom ?? [{}]);
        }
        setMode(next as Mode);
    }

    useEffect(() => {
        if (mode !== 'text' || text === synced.current) return;

        let current = true;
        const timer = setTimeout(() => {
            postJson<{ steps: Step[] }>('/parsed-transformations', { transformation: text })
                .then(({ steps }) => {
                    if (!current) return;
                    synced.current = text;
                    setTextError(null);
                    latestOnChange.current(steps);
                })
                .catch((failure: Error) => current && setTextError(failure.message));
        }, 400);

        return () => {
            current = false;
            clearTimeout(timer);
        };
    }, [mode, text]);

    const update = (index: number, step: Step) => onChange(value.map((old, i) => (i === index ? step : old)));
    const remove = (index: number) => onChange(value.filter((_, i) => i !== index));
    const addStep = () => onChange([...value, {}]);
    const canAdd = value.length < MAX_STEPS;
    const render = (step: Step, index: number) =>
        isPresetStep(step) ? (
            <PresetField value={step.preset} presets={presets ?? []} onChange={(preset) => update(index, { preset })} />
        ) : (
            <OperationsFields step={step} onChange={(next) => update(index, next)} />
        );

    return (
        <Tabs value={mode} onValueChange={switchMode} className="gap-3">
            <TabsList>
                {offersPresets && <TabsTrigger value="preset">Preset</TabsTrigger>}
                <TabsTrigger value="custom">Custom</TabsTrigger>
                <TabsTrigger value="text">Text</TabsTrigger>
            </TabsList>

            {offersPresets && startsWithPreset(value) && (
                <TabsContent value="preset" className="flex flex-col gap-3">
                    <StepCard title="Start from">{render(value[0]!, 0)}</StepCard>
                    {value.slice(1).map((step, offset) => (
                        <StepCard
                            key={offset + 1}
                            title={`Adjustment ${offset + 1}`}
                            removeLabel={`Remove adjustment ${offset + 1}`}
                            onRemove={() => remove(offset + 1)}
                        >
                            {render(step, offset + 1)}
                        </StepCard>
                    ))}
                    <AddStepButton label="Add adjustments" disabled={!canAdd} onClick={addStep} />
                    <p className="text-xs text-muted-foreground">
                        Adjustments run after the preset, on its result: a different format, an effect, a smaller size.
                    </p>
                </TabsContent>
            )}

            <TabsContent value="custom" className="flex flex-col gap-3">
                {value.map((step, index) => (
                    <StepCard
                        key={index}
                        title={value.length > 1 ? `Step ${index + 1}` : 'Transformation'}
                        removeLabel={`Remove step ${index + 1}`}
                        onRemove={value.length > 1 ? () => remove(index) : undefined}
                    >
                        {render(step, index)}
                    </StepCard>
                ))}
                <AddStepButton label="Add step" disabled={!canAdd} onClick={addStep} />
                <p className="text-xs text-muted-foreground">
                    Steps run in order, so a later step works on the result of the ones before it.
                </p>
            </TabsContent>

            <TabsContent value="text" className="flex flex-col gap-2">
                <Label htmlFor="transformation-text">Transformation</Label>
                <Input
                    id="transformation-text"
                    className="font-mono"
                    placeholder="t_thumbnail/c_fill,g_north,w_400,h_300/e_grayscale"
                    value={text}
                    onChange={(event) => setText(event.target.value)}
                />
                <InputError message={textError ?? undefined} />
                <p className="text-xs text-muted-foreground">
                    Separate steps with <code>/</code> and parameters with <code>,</code>. Use <code>t_name</code> for a
                    preset, anywhere in the chain.
                </p>
            </TabsContent>

            <InputError message={error} />
        </Tabs>
    );
}

function AddStepButton({ label, disabled, onClick }: { label: string; disabled: boolean; onClick: () => void }) {
    return (
        <div>
            <Button type="button" variant="outline" size="sm" disabled={disabled} onClick={onClick}>
                <Plus /> {label}
            </Button>
        </div>
    );
}

function StepCard({
    title,
    removeLabel,
    onRemove,
    children,
}: {
    title: string;
    removeLabel?: string;
    onRemove?: () => void;
    children: ReactNode;
}) {
    const id = useId();

    return (
        <div role="group" aria-labelledby={id} className="flex flex-col gap-4 rounded-xl border p-4">
            <div className="flex items-center gap-2">
                <span id={id} className="flex-1 text-xs font-medium text-muted-foreground uppercase">
                    {title}
                </span>
                {onRemove && (
                    <Button
                        type="button"
                        variant="ghost"
                        size="icon"
                        className="size-7"
                        aria-label={removeLabel}
                        onClick={onRemove}
                    >
                        <X />
                    </Button>
                )}
            </div>
            {children}
        </div>
    );
}

function PresetField({
    value,
    presets,
    onChange,
}: {
    value: string;
    presets: string[];
    onChange: (preset: string) => void;
}) {
    const id = useId();
    const names = presets.includes(value) ? presets : [value, ...presets];

    return (
        <Field id={id} label="Preset">
            <Select value={value} onValueChange={onChange}>
                <SelectTrigger id={id} className="w-full">
                    <SelectValue />
                </SelectTrigger>
                <SelectContent>
                    {names.map((name) => (
                        <SelectItem key={name} value={name}>
                            t_{name}
                        </SelectItem>
                    ))}
                </SelectContent>
            </Select>
        </Field>
    );
}

function OperationsFields({ step, onChange }: { step: Operations; onChange: (step: Operations) => void }) {
    const id = useId();
    const set = <K extends keyof Operations>(key: K, value: Operations[K] | undefined) => {
        const next = { ...step, [key]: value };
        if (value === undefined) delete next[key];
        onChange(next);
    };
    const effect = (name: EffectName) => step.effects?.find((candidate) => candidate.effect === name);
    const setEffect = (name: EffectName, on: boolean, value?: number) => {
        const others = (step.effects ?? []).filter((candidate) => candidate.effect !== name);
        const effects = on ? [...others, value === undefined ? { effect: name } : { effect: name, value }] : others;
        set('effects', effects.length > 0 ? effects : undefined);
    };
    const focusable = step.crop !== undefined && FOCUSED_CROPS.includes(step.crop);

    return (
        <div className="flex flex-col gap-5">
            <Section title="Resize">
                <Field id={`${id}-width`} label="Width (px)">
                    <NumberInput id={`${id}-width`} value={step.width} onChange={(value) => set('width', value)} />
                </Field>
                <Field id={`${id}-height`} label="Height (px)">
                    <NumberInput id={`${id}-height`} value={step.height} onChange={(value) => set('height', value)} />
                </Field>
                <Field id={`${id}-crop`} label="Resize mode">
                    <OptionalSelect
                        id={`${id}-crop`}
                        value={step.crop}
                        placeholder="Default (scale)"
                        options={CROP_MODES}
                        onChange={(value) => set('crop', value)}
                    />
                </Field>
                <Field id={`${id}-ratio`} label="Aspect ratio">
                    <OptionalSelect
                        id={`${id}-ratio`}
                        value={step.aspect_ratio}
                        placeholder="Keep"
                        options={[
                            ...new Set([...ASPECT_RATIOS, ...(step.aspect_ratio ? [step.aspect_ratio] : [])]),
                        ].map((ratio) => ({ value: ratio, label: ratio }))}
                        onChange={(value) => set('aspect_ratio', value)}
                    />
                </Field>
                <Field id={`${id}-dpr`} label="Pixel density">
                    <OptionalSelect
                        id={`${id}-dpr`}
                        value={step.dpr?.toString()}
                        placeholder="1×"
                        options={DPRS.map((dpr) => ({ value: dpr.toString(), label: `${dpr}×` }))}
                        onChange={(value) => set('dpr', value === undefined ? undefined : Number(value))}
                    />
                </Field>
                <div className="flex flex-col gap-1.5">
                    <span className={cn('text-xs text-muted-foreground', !focusable && 'opacity-50')}>Focus</span>
                    <GravityPicker
                        value={step.gravity}
                        disabled={!focusable}
                        onChange={(value) => set('gravity', value)}
                    />
                </div>
                {step.crop === 'crop' && (
                    <>
                        <Field id={`${id}-x`} label="Left (px)">
                            <NumberInput id={`${id}-x`} value={step.x} onChange={(value) => set('x', value)} />
                        </Field>
                        <Field id={`${id}-y`} label="Top (px)">
                            <NumberInput id={`${id}-y`} value={step.y} onChange={(value) => set('y', value)} />
                        </Field>
                    </>
                )}
            </Section>

            <Section title="Adjust">
                <Field id={`${id}-angle`} label="Rotate or flip">
                    <OptionalSelect
                        id={`${id}-angle`}
                        value={step.angle}
                        placeholder="None"
                        options={ANGLES}
                        onChange={(value) => set('angle', value)}
                    />
                </Field>
                {ADJUSTMENTS.map(({ effect: name, label, min, max }) => (
                    <Field key={name} id={`${id}-${name}`} label={`${label} (${min} to ${max})`}>
                        <NumberInput
                            id={`${id}-${name}`}
                            signed={min < 0}
                            value={effect(name)?.value}
                            onChange={(value) => setEffect(name, value !== undefined, value)}
                        />
                    </Field>
                ))}
                {TOGGLES.map(({ effect: name, label }) => (
                    <div key={name} className="flex items-center gap-2 self-end pb-1.5">
                        <Switch
                            id={`${id}-${name}`}
                            checked={effect(name) !== undefined}
                            onCheckedChange={(checked) => setEffect(name, checked)}
                        />
                        <Label htmlFor={`${id}-${name}`}>{label}</Label>
                    </div>
                ))}
            </Section>

            <Section title="Output">
                <Field id={`${id}-format`} label="Format">
                    <OptionalSelect
                        id={`${id}-format`}
                        value={step.format}
                        placeholder="Keep the source's"
                        options={FORMATS}
                        onChange={(value) => set('format', value)}
                    />
                </Field>
                <Field id={`${id}-quality`} label="Quality (1 to 100, or auto)">
                    <Input
                        id={`${id}-quality`}
                        placeholder="80"
                        value={step.quality?.toString() ?? ''}
                        onChange={(event) => {
                            const input = event.target.value.trim().toLowerCase();
                            if (input === '') set('quality', undefined);
                            else if ('auto'.startsWith(input)) set('quality', 'auto');
                            else if (/^\d{1,3}$/.test(input)) set('quality', Number(input));
                        }}
                    />
                </Field>
                <Field id={`${id}-background`} label="Background">
                    <div className="flex items-center gap-2">
                        <input
                            id={`${id}-background`}
                            type="color"
                            className="h-9 w-12 cursor-pointer rounded-md border bg-transparent p-1"
                            value={`#${step.background ?? 'ffffff'}`}
                            onChange={(event) => set('background', event.target.value.slice(1))}
                        />
                        {step.background ? (
                            <Button
                                type="button"
                                variant="ghost"
                                size="sm"
                                aria-label="Clear background"
                                onClick={() => set('background', undefined)}
                            >
                                <X /> #{step.background}
                            </Button>
                        ) : (
                            <span className="text-xs text-muted-foreground">For padding and transparency</span>
                        )}
                    </div>
                </Field>
            </Section>
        </div>
    );
}

function Section({ title, children }: { title: string; children: ReactNode }) {
    return (
        <section className="flex flex-col gap-2">
            <h4 className="text-sm font-medium">{title}</h4>
            <div className="grid grid-cols-2 gap-3 sm:grid-cols-3">{children}</div>
        </section>
    );
}

function Field({ id, label, children }: { id: string; label: string; children: ReactNode }) {
    return (
        <div className="flex min-w-0 flex-col gap-1.5">
            <Label htmlFor={id} className="text-xs font-normal text-muted-foreground">
                {label}
            </Label>
            {children}
        </div>
    );
}

function NumberInput({
    id,
    value,
    signed = false,
    onChange,
}: {
    id: string;
    value: number | undefined;
    signed?: boolean;
    onChange: (value: number | undefined) => void;
}) {
    const [sign, setSign] = useState(false);

    return (
        <Input
            id={id}
            inputMode="numeric"
            value={sign && value === undefined ? '-' : (value?.toString() ?? '')}
            onChange={(event) => {
                const input = event.target.value.replace(signed ? /[^\d-]/g : /\D/g, '').replace(/(?!^)-/g, '');
                const parsed = Number.parseInt(input, 10);
                setSign(input === '-');
                onChange(Number.isNaN(parsed) ? undefined : parsed);
            }}
        />
    );
}

function OptionalSelect<T extends string>({
    id,
    value,
    placeholder,
    options,
    onChange,
}: {
    id: string;
    value: T | undefined;
    placeholder: string;
    options: { value: T; label: string }[];
    onChange: (value: T | undefined) => void;
}) {
    return (
        <Select value={value ?? NONE} onValueChange={(next) => onChange(next === NONE ? undefined : (next as T))}>
            <SelectTrigger id={id} className="w-full">
                <SelectValue />
            </SelectTrigger>
            <SelectContent>
                <SelectItem value={NONE}>{placeholder}</SelectItem>
                {options.map((option) => (
                    <SelectItem key={option.value} value={option.value}>
                        {option.label}
                    </SelectItem>
                ))}
            </SelectContent>
        </Select>
    );
}

function GravityPicker({
    value,
    disabled,
    onChange,
}: {
    value: Operations['gravity'];
    disabled: boolean;
    onChange: (value: Operations['gravity']) => void;
}) {
    const selected = value ?? 'center';

    return (
        <div role="group" aria-label="Focus" className="grid w-fit grid-cols-3 gap-1">
            {GRAVITIES.map((gravity) => (
                <button
                    key={gravity}
                    type="button"
                    disabled={disabled}
                    aria-label={`Focus ${gravity.replace('_', ' ')}`}
                    aria-pressed={!disabled && selected === gravity}
                    onClick={() => onChange(gravity === 'center' ? undefined : gravity)}
                    className={cn(
                        'size-5 rounded-sm border transition-colors disabled:cursor-not-allowed disabled:opacity-50',
                        !disabled && selected === gravity ? 'border-primary bg-primary' : 'hover:bg-muted',
                    )}
                />
            ))}
        </div>
    );
}
