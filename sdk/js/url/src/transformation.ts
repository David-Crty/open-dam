/**
 * The steps of a transformation, in the shape the server serializes a parsed transformation's steps
 * to, and `toTransformationString`, which writes them as the canonical string the server's parser
 * normalizes to.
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

/** The most steps a transformation may chain. */
export const MAX_STEPS = 10;

export function isPresetStep(step: Step): step is PresetStep {
    return 'preset' in step;
}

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
