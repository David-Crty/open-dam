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
});
