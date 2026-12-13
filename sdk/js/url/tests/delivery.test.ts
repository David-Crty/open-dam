import { describe, expect, it } from 'vitest';

import { OpenDam } from '../src';

describe('OpenDam', () => {
    const dam = new OpenDam('https://dam.example.com/');

    it('delivers an asset as it is without a transformation', () => {
        expect(dam.imageUrl('hero-ab12cd', 'jpg')).toBe('https://dam.example.com/media/hero-ab12cd.jpg');
    });

    it('writes a chain of steps into the path', () => {
        expect(
            dam.imageUrl('hero-ab12cd', 'webp', [{ crop: 'fill', width: 400, height: 300 }, { preset: 'card' }]),
        ).toBe('https://dam.example.com/media/c_fill,w_400,h_300/t_card/hero-ab12cd.webp');
    });

    it('takes a transformation string as it is', () => {
        expect(dam.imageUrl('hero-ab12cd', 'jpg', 't_card')).toBe(
            'https://dam.example.com/media/t_card/hero-ab12cd.jpg',
        );
    });

    it('resizes last, in the format the browser prefers', () => {
        expect(dam.resizedUrl('hero-ab12cd', 'jpg', [{ crop: 'fill', aspect_ratio: '16:9' }], 640)).toBe(
            'https://dam.example.com/media/c_fill,ar_16:9/c_limit,w_640,f_auto/hero-ab12cd.jpg',
        );
        expect(dam.resizedUrl('hero-ab12cd', 'jpg', '', 640)).toBe(
            'https://dam.example.com/media/c_limit,w_640,f_auto/hero-ab12cd.jpg',
        );
    });

    it('keeps a format the transformation fixes', () => {
        expect(dam.resizedUrl('hero-ab12cd', 'png', [{ format: 'png' }], 320)).toBe(
            'https://dam.example.com/media/f_png/c_limit,w_320/hero-ab12cd.png',
        );
        expect(dam.resizedUrl('hero-ab12cd', 'jpg', 'e_grayscale,f_webp', 320)).toBe(
            'https://dam.example.com/media/e_grayscale,f_webp/c_limit,w_320/hero-ab12cd.jpg',
        );
    });

    it('offers each width in a srcset', () => {
        expect(dam.srcSet('hero-ab12cd', 'jpg', 't_card', [320, 640])).toBe(
            'https://dam.example.com/media/t_card/c_limit,w_320,f_auto/hero-ab12cd.jpg 320w, ' +
                'https://dam.example.com/media/t_card/c_limit,w_640,f_auto/hero-ab12cd.jpg 640w',
        );
    });
});
