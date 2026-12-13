import type { Angle, Crop, EffectName, Format, Gravity } from '@open-dam/url';

/** The choices the transformation editor offers, with their labels. The model itself is `@open-dam/url`'s. */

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
