import { describe, expect, it } from 'vitest';

import { fixedFormat, toTransformationString } from '../src';

describe('toTransformationString', () => {
    it('is empty without steps or parameters', () => {
        expect(toTransformationString([])).toBe('');
        expect(toTransformationString([{}])).toBe('');
    });

    it('writes parameters in the canonical order the server uses', () => {
        expect(
            toTransformationString([
                {
                    format: 'webp',
                    quality: 75,
                    background: 'FF8800',
                    effects: [{ effect: 'blur', value: 300 }, { effect: 'grayscale' }],
                    angle: 'hflip',
                    dpr: 1.5,
                    y: 10,
                    x: 20,
                    height: 300,
                    width: 400,
                    aspect_ratio: '16:9',
                    gravity: 'north',
                    crop: 'fill',
                },
            ]),
        ).toBe(
            'c_fill,g_north,ar_16:9,w_400,h_300,x_20,y_10,dpr_1.5,a_hflip,e_blur:300,e_grayscale,b_rgb:ff8800,q_75,f_webp',
        );
    });

    it('chains steps and presets in order', () => {
        expect(toTransformationString([{ preset: 'card' }, { quality: 'auto', dpr: 2 }])).toBe('t_card/dpr_2,q_auto');
    });
});

describe('fixedFormat', () => {
    it('follows the last step that fixes a format', () => {
        expect(fixedFormat([{ format: 'png' }, { width: 10 }, { format: 'webp' }])).toBe('webp');
        expect(fixedFormat([{ format: 'png' }, { format: 'auto' }])).toBeNull();
        expect(fixedFormat([{ preset: 'card' }])).toBeNull();
    });
});
