/**
 * The transformation model the editor works with. It is the shape the server serializes a parsed
 * transformation's steps to (`src/support/transformations.rs`), and `toTransformationString`
 * writes the same canonical string the server's parser normalizes to.
 */

export type Crop = 'scale' | 'fit' | 'limit' | 'fill' | 'pad' | 'crop';
export type Gravity =
    | 'center'
    | 'north'
    | 'south'
    | 'east'
    | 'west'
    | 'north_east'
    | 'north_west'
    | 'south_east'
    | 'south_west';
export type Angle = '90' | '180' | '270' | 'hflip' | 'vflip';
export type Format = 'auto' | 'jpg' | 'png' | 'webp' | 'avif' | 'gif';
export type EffectName = 'grayscale' | 'negate' | 'blur' | 'sharpen' | 'brightness' | 'contrast';

export interface Effect {
    effect: EffectName;
    value?: number;
}

export interface Operations {
    crop?: Crop;
    gravity?: Gravity;
    /** A reduced ratio such as `16:9`. */
    aspect_ratio?: string;
    width?: number;
    height?: number;
    x?: number;
    y?: number;
    dpr?: number;
    angle?: Angle;
    effects?: Effect[];
    /** A hex color without `#`, such as `ff8800`. */
    background?: string;
    quality?: number | 'auto';
    format?: Format;
}

export interface PresetStep {
    preset: string;
}

export type Step = PresetStep | Operations;

export const MAX_STEPS = 10;

export function isPresetStep(step: Step): step is PresetStep {
    return 'preset' in step;
}

export const CROP_MODES: { value: Crop; label: string }[] = [
    { value: 'limit', label: 'Limit (never enlarge)' },
    { value: 'fit', label: 'Fit inside' },
    { value: 'fill', label: 'Fill and crop' },
    { value: 'pad', label: 'Pad' },
    { value: 'scale', label: 'Stretch' },
    { value: 'crop', label: 'Crop region' },
];

/** Modes that cut or pad the image, where the focus decides what stays. */
export const FOCUSED_CROPS: Crop[] = ['fill', 'pad', 'crop'];

export const GRAVITIES: Gravity[] = [
    'north_west',
    'north',
    'north_east',
    'west',
    'center',
    'east',
    'south_west',
    'south',
    'south_east',
];

export const ANGLES: { value: Angle; label: string }[] = [
    { value: '90', label: 'Rotate 90°' },
    { value: '180', label: 'Rotate 180°' },
    { value: '270', label: 'Rotate 270°' },
    { value: 'hflip', label: 'Flip horizontally' },
    { value: 'vflip', label: 'Flip vertically' },
];

export const FORMATS: { value: Format; label: string }[] = [
    { value: 'auto', label: 'Automatic' },
    { value: 'jpg', label: 'JPEG' },
    { value: 'png', label: 'PNG' },
    { value: 'webp', label: 'WebP (lossless)' },
    { value: 'avif', label: 'AVIF' },
    { value: 'gif', label: 'GIF' },
];

export const ASPECT_RATIOS = ['1:1', '4:3', '3:2', '16:9', '21:9', '3:4', '2:3', '9:16'];

export const DPRS = [1, 1.5, 2, 3];

/** Effects that take a value, with the range the server accepts and the value it assumes. */
export const ADJUSTMENTS: { effect: EffectName; label: string; min: number; max: number; fallback: number }[] = [
    { effect: 'blur', label: 'Blur', min: 1, max: 2000, fallback: 100 },
    { effect: 'sharpen', label: 'Sharpen', min: 1, max: 2000, fallback: 100 },
    { effect: 'brightness', label: 'Brightness', min: -99, max: 100, fallback: 20 },
    { effect: 'contrast', label: 'Contrast', min: -100, max: 100, fallback: 20 },
];

export const TOGGLES: { effect: EffectName; label: string }[] = [
    { effect: 'grayscale', label: 'Grayscale' },
    { effect: 'negate', label: 'Negative' },
];

/** Writes a step as its component, with parameters in the server's canonical order. */
export function toComponent(step: Step): string {
    if (isPresetStep(step)) return `t_${step.preset}`;

    const params: string[] = [];
    if (step.crop) params.push(`c_${step.crop}`);
    if (step.gravity) params.push(`g_${step.gravity}`);
    if (step.aspect_ratio) params.push(`ar_${step.aspect_ratio}`);
    if (step.width) params.push(`w_${step.width}`);
    if (step.height) params.push(`h_${step.height}`);
    if (step.x) params.push(`x_${step.x}`);
    if (step.y) params.push(`y_${step.y}`);
    if (step.dpr) params.push(`dpr_${step.dpr}`);
    if (step.angle) params.push(`a_${step.angle}`);
    for (const { effect, value } of step.effects ?? []) {
        params.push(value === undefined ? `e_${effect}` : `e_${effect}:${value}`);
    }
    if (step.background) params.push(`b_rgb:${step.background.toLowerCase()}`);
    if (step.quality !== undefined) params.push(`q_${step.quality}`);
    if (step.format) params.push(`f_${step.format}`);

    return params.join(',');
}

/** The transformation string for a chain of steps, such as `t_card/c_fill,w_400/e_grayscale`. */
export function toTransformationString(steps: Step[]): string {
    return steps.map(toComponent).filter(Boolean).join('/');
}

/** The output format the chain fixes, where later steps win, or `null` for the source's or a negotiated one. */
export function fixedFormat(steps: Step[]): Exclude<Format, 'auto'> | null {
    const format = steps
        .filter((step): step is Operations => !isPresetStep(step))
        .map((step) => step.format)
        .filter(Boolean)
        .at(-1);

    return format && format !== 'auto' ? format : null;
}
