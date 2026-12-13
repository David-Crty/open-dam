import {
    type EffectName,
    isPresetStep,
    MAX_STEPS,
    type Operations,
    type Step,
    toComponent,
    toTransformationString,
} from '@open-dam/url';
import { ChevronRight, Plus, X } from 'lucide-react';
import { type ReactNode, useEffect, useEffectEvent, useId, useRef, useState } from 'react';

import { Code } from '@/components/code';
import InputError from '@/components/input-error';
import { Button } from '@/components/ui/button';
import { Collapsible, CollapsibleContent, CollapsibleTrigger } from '@/components/ui/collapsible';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { Slider } from '@/components/ui/slider';
import { Switch } from '@/components/ui/switch';
import { Tabs, TabsContent, TabsList, TabsTrigger } from '@/components/ui/tabs';
import { postJson } from '@/lib/http';
import {
    ADJUSTMENTS,
    ANGLES,
    ASPECT_RATIOS,
    CROP_MODES,
    DPRS,
    FOCUSED_CROPS,
    FORMATS,
    GRAVITIES,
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
    const remembered = useRef<{ preset: Step[] | null; custom: Step[] | null }>({ preset: null, custom: null });
    const textId = useId();
    const applyParsed = useEffectEvent((steps: Step[]) => onChange(steps));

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
                    applyParsed(steps);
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
            <TabsList className="w-full">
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
                            summary={toComponent(step)}
                            removeLabel={`Remove adjustment ${offset + 1}`}
                            onRemove={() => remove(offset + 1)}
                        >
                            {render(step, offset + 1)}
                        </StepCard>
                    ))}
                    <AddStepButton
                        label="Add adjustments"
                        hint="Adjustments run on the preset's result: a different format, an effect, a smaller size."
                        disabled={!canAdd}
                        onClick={addStep}
                    />
                </TabsContent>
            )}

            <TabsContent value="custom" className="flex flex-col gap-3">
                {value.map((step, index) => (
                    <StepCard
                        key={index}
                        title={value.length > 1 ? `Step ${index + 1}` : undefined}
                        summary={value.length > 1 ? toComponent(step) : undefined}
                        removeLabel={`Remove step ${index + 1}`}
                        onRemove={value.length > 1 ? () => remove(index) : undefined}
                    >
                        {render(step, index)}
                    </StepCard>
                ))}
                <AddStepButton
                    label="Add step"
                    hint="Steps run in order, each on the result of the one before."
                    disabled={!canAdd}
                    onClick={addStep}
                />
            </TabsContent>

            <TabsContent value="text" className="flex flex-col gap-2">
                <Label htmlFor={textId}>Transformation</Label>
                <Input
                    id={textId}
                    className="font-mono"
                    placeholder="t_thumbnail/c_fill,g_north,w_400,h_300/e_grayscale"
                    value={text}
                    aria-invalid={textError !== null}
                    onChange={(event) => setText(event.target.value)}
                />
                <InputError message={textError ?? undefined} />
                <p className="text-xs text-muted-foreground">
                    Separate steps with <Code>/</Code> and parameters with <Code>,</Code>. Use <Code>t_name</Code> for a
                    preset, anywhere in the chain.
                </p>
            </TabsContent>

            <InputError message={error} />
        </Tabs>
    );
}

function AddStepButton({
    label,
    hint,
    disabled,
    onClick,
}: {
    label: string;
    hint: string;
    disabled: boolean;
    onClick: () => void;
}) {
    return (
        <div className="flex flex-wrap items-center gap-x-3 gap-y-1">
            <Button type="button" variant="outline" size="sm" disabled={disabled} onClick={onClick}>
                <Plus /> {label}
            </Button>
            <p className="text-xs text-muted-foreground">{hint}</p>
        </div>
    );
}

function StepCard({
    title,
    summary,
    removeLabel,
    onRemove,
    children,
}: {
    title?: string;
    summary?: string;
    removeLabel?: string;
    onRemove?: () => void;
    children: ReactNode;
}) {
    const id = useId();

    return (
        <div role="group" aria-labelledby={title ? id : undefined} className="rounded-xl border bg-card">
            {title && (
                <div className="flex min-h-11 items-center gap-3 border-b py-1.5 pr-1.5 pl-4">
                    <span id={id} className="text-sm font-medium">
                        {title}
                    </span>
                    <code className="min-w-0 flex-1 truncate font-mono text-xs text-muted-foreground">{summary}</code>
                    {onRemove && (
                        <Button
                            type="button"
                            variant="ghost"
                            size="icon-sm"
                            aria-label={removeLabel}
                            onClick={onRemove}
                        >
                            <X />
                        </Button>
                    )}
                </div>
            )}
            <div className="p-4">{children}</div>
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
                <SelectTrigger id={id} className="w-full font-mono">
                    <SelectValue />
                </SelectTrigger>
                <SelectContent>
                    {names.map((name) => (
                        <SelectItem key={name} value={name} className="font-mono">
                            t_{name}
                        </SelectItem>
                    ))}
                </SelectContent>
            </Select>
        </Field>
    );
}

/** What a step's adjustments and output settings do, in words, for their collapsed sections. */
function adjustSummary(step: Operations): string {
    const angle = ANGLES.find((option) => option.value === step.angle)?.label;
    const effects = (step.effects ?? []).map(({ effect, value }) => {
        const label = [...ADJUSTMENTS, ...TOGGLES].find((option) => option.effect === effect)?.label ?? effect;
        return value === undefined ? label : `${label} ${value}`;
    });

    return [angle, ...effects].filter(Boolean).join(' · ');
}

function outputSummary(step: Operations): string {
    return [
        FORMATS.find((option) => option.value === step.format)?.label,
        step.quality !== undefined && `Quality ${step.quality}`,
        step.background && `Background #${step.background}`,
    ]
        .filter(Boolean)
        .join(' · ');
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
        <div className="flex flex-col gap-4">
            <div className="grid grid-cols-2 gap-3 sm:grid-cols-3">
                <Field id={`${id}-width`} label="Width (px)">
                    <NumberInput
                        id={`${id}-width`}
                        placeholder="Auto"
                        value={step.width}
                        onChange={(value) => set('width', value)}
                    />
                </Field>
                <Field id={`${id}-height`} label="Height (px)">
                    <NumberInput
                        id={`${id}-height`}
                        placeholder="Auto"
                        value={step.height}
                        onChange={(value) => set('height', value)}
                    />
                </Field>
                <Field id={`${id}-crop`} label="Resize mode">
                    <OptionalSelect
                        id={`${id}-crop`}
                        value={step.crop}
                        placeholder="Default (stretch)"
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
                        options={DPRS.filter((dpr) => dpr !== 1 || step.dpr === 1).map((dpr) => ({
                            value: dpr.toString(),
                            label: `${dpr}×`,
                        }))}
                        onChange={(value) => set('dpr', value === undefined ? undefined : Number(value))}
                    />
                </Field>
                {focusable && (
                    <div className="row-span-2 flex flex-col gap-1.5">
                        <span className="text-xs text-muted-foreground">Focus</span>
                        <GravityPicker value={step.gravity} onChange={(value) => set('gravity', value)} />
                    </div>
                )}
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
            </div>

            <Section title="Adjust" summary={adjustSummary(step)}>
                <div className="grid grid-cols-2 items-end gap-3">
                    <Field id={`${id}-angle`} label="Rotate or flip">
                        <OptionalSelect
                            id={`${id}-angle`}
                            value={step.angle}
                            placeholder="None"
                            options={ANGLES}
                            onChange={(value) => set('angle', value)}
                        />
                    </Field>
                    <div className="flex h-9 flex-wrap items-center gap-x-5 gap-y-2">
                        {TOGGLES.map(({ effect: name, label }) => (
                            <div key={name} className="flex items-center gap-2">
                                <Switch
                                    id={`${id}-${name}`}
                                    checked={effect(name) !== undefined}
                                    onCheckedChange={(checked) => setEffect(name, checked)}
                                />
                                <Label htmlFor={`${id}-${name}`} className="font-normal">
                                    {label}
                                </Label>
                            </div>
                        ))}
                    </div>
                </div>
                <div className="grid gap-x-6 gap-y-4 sm:grid-cols-2">
                    {ADJUSTMENTS.map(({ effect: name, label, min, max }) => (
                        <AdjustmentField
                            key={name}
                            id={`${id}-${name}`}
                            label={label}
                            min={min}
                            max={max}
                            value={effect(name)?.value}
                            onChange={(value) => setEffect(name, value !== undefined, value)}
                        />
                    ))}
                </div>
            </Section>

            <Section title="Output" summary={outputSummary(step)}>
                <div className="grid grid-cols-2 gap-3 sm:grid-cols-3">
                    <Field id={`${id}-format`} label="Format">
                        <OptionalSelect
                            id={`${id}-format`}
                            value={step.format}
                            placeholder="Keep the source's"
                            options={FORMATS}
                            onChange={(value) => set('format', value)}
                        />
                    </Field>
                    <Field id={`${id}-quality`} label="Quality">
                        <Input
                            id={`${id}-quality`}
                            placeholder="1–100 or auto"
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
                        <div className="flex h-9 items-center gap-1">
                            <input
                                id={`${id}-background`}
                                type="color"
                                className="h-9 w-11 shrink-0 cursor-pointer rounded-md border bg-transparent p-1"
                                value={`#${step.background ?? 'ffffff'}`}
                                onChange={(event) => set('background', event.target.value.slice(1))}
                            />
                            {step.background ? (
                                <Button
                                    type="button"
                                    variant="ghost"
                                    size="sm"
                                    className="min-w-0 font-mono"
                                    aria-label="Clear background"
                                    onClick={() => set('background', undefined)}
                                >
                                    #{step.background} <X />
                                </Button>
                            ) : (
                                <span className="px-2 text-xs text-muted-foreground">For padding</span>
                            )}
                        </div>
                    </Field>
                </div>
            </Section>
        </div>
    );
}

/** A group of less common settings, folded away with a summary of what it sets until it's opened. */
function Section({ title, summary, children }: { title: string; summary: string; children: ReactNode }) {
    const [open, setOpen] = useState(summary !== '');

    return (
        <Collapsible open={open} onOpenChange={setOpen} className="border-t pt-3">
            <CollapsibleTrigger className="group/section -mx-1 flex w-[calc(100%+0.5rem)] items-center gap-2 rounded-md px-1 py-0.5 text-left text-sm font-medium outline-none focus-visible:ring-3 focus-visible:ring-ring/50">
                <ChevronRight className="size-4 shrink-0 text-muted-foreground transition-transform duration-200 ease-out group-data-[state=open]/section:rotate-90" />
                {title}
                {!open && summary && (
                    <span className="min-w-0 flex-1 truncate text-xs font-normal text-muted-foreground">{summary}</span>
                )}
            </CollapsibleTrigger>
            <CollapsibleContent className="flex flex-col gap-4 pt-3">{children}</CollapsibleContent>
        </Collapsible>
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

/** An effect strength, typed or dragged, where 0 (or clearing the field) turns the effect off. */
function AdjustmentField({
    id,
    label,
    min,
    max,
    value,
    onChange,
}: {
    id: string;
    label: string;
    min: number;
    max: number;
    value: number | undefined;
    onChange: (value: number | undefined) => void;
}) {
    return (
        <div className="flex min-w-0 flex-col gap-2">
            <div className="flex items-center justify-between gap-2">
                <Label htmlFor={id} className="text-xs font-normal text-muted-foreground">
                    {label}
                </Label>
                <NumberInput
                    id={id}
                    signed={min < 0}
                    placeholder="Off"
                    className="h-7 w-16 px-2 text-right font-mono text-xs"
                    value={value}
                    onChange={onChange}
                />
            </div>
            <Slider
                aria-label={label}
                min={Math.min(0, min)}
                max={max}
                className={cn((value === undefined || min < 0) && '**:data-[slot=slider-range]:hidden')}
                value={[value ?? 0]}
                onValueChange={([next]) => onChange(next ? next : undefined)}
            />
        </div>
    );
}

function NumberInput({
    id,
    value,
    signed = false,
    placeholder,
    className,
    onChange,
}: {
    id: string;
    value: number | undefined;
    signed?: boolean;
    placeholder?: string;
    className?: string;
    onChange: (value: number | undefined) => void;
}) {
    const [sign, setSign] = useState(false);

    return (
        <Input
            id={id}
            inputMode="numeric"
            placeholder={placeholder}
            className={className}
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
    onChange,
}: {
    value: Operations['gravity'];
    onChange: (value: Operations['gravity']) => void;
}) {
    const selected = value ?? 'center';

    return (
        <div role="group" aria-label="Focus" className="grid w-fit grid-cols-3 gap-1 rounded-lg border p-1">
            {GRAVITIES.map((gravity) => (
                <button
                    key={gravity}
                    type="button"
                    aria-label={`Focus ${gravity.replace('_', ' ')}`}
                    aria-pressed={selected === gravity}
                    onClick={() => onChange(gravity === 'center' ? undefined : gravity)}
                    className="group/focus flex size-7 items-center justify-center rounded-md outline-none hover:bg-muted focus-visible:ring-3 focus-visible:ring-ring/50"
                >
                    <span
                        className={cn(
                            'size-2 rounded-full bg-muted-foreground/40 transition-all duration-200 ease-spring group-hover/focus:bg-muted-foreground',
                            selected === gravity && 'size-3 bg-primary group-hover/focus:bg-primary',
                        )}
                    />
                </button>
            ))}
        </div>
    );
}
