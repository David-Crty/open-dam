import { describe, expect, it } from 'vitest';

import { fixedFormat, toTransformationString } from '../src';

describe('toTransformationString', () => {
    it('skips steps without parameters', () => {
        expect(toTransformationString([{}, { width: 10 }, {}])).toBe('w_10');
    });

    it('writes parameters in canonical order, whatever order the step lists them in', () => {
        expect(toTransformationString([{ format: 'webp', background: 'FF8800', width: 400, crop: 'fill' }])).toBe(
            'c_fill,w_400,b_rgb:ff8800,f_webp',
        );
    });
});

describe('fixedFormat', () => {
    it('follows the last step that fixes a format', () => {
        expect(fixedFormat([{ format: 'png' }, { width: 10 }, { format: 'webp' }])).toBe('webp');
        expect(fixedFormat([{ format: 'png' }, { format: 'auto' }])).toBeNull();
        expect(fixedFormat([{ preset: 'card' }])).toBeNull();
    });
});
