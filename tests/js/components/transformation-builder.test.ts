import { buildTransformation } from '@/components/transformation-builder';

const base = {
    preset: 'none',
    width: '',
    height: '',
    crop: 'limit',
    gravity: 'center',
    format: 'jpg',
    quality: '80',
    grayscale: false,
    blur: '',
};

describe('buildTransformation', () => {
    it('is empty when nothing is chosen', () => {
        expect(buildTransformation(base)).toBe('');
    });

    it('resizes with the crop mode, and focuses only modes that crop', () => {
        expect(buildTransformation({ ...base, width: '400', gravity: 'north' })).toBe('c_limit,w_400');
        expect(buildTransformation({ ...base, width: '400', height: '300', crop: 'fill', gravity: 'north' })).toBe(
            'c_fill,g_north,w_400,h_300',
        );
    });

    it('adds effects, non-default quality, and automatic format', () => {
        expect(buildTransformation({ ...base, grayscale: true, blur: '200', quality: '60', format: 'auto' })).toBe(
            'e_grayscale,e_blur:200,q_60,f_auto',
        );
    });

    it('puts a preset first, as its own component', () => {
        expect(buildTransformation({ ...base, preset: 'thumbnail', width: '200' })).toBe('t_thumbnail/c_limit,w_200');
        expect(buildTransformation({ ...base, preset: 'thumbnail' })).toBe('t_thumbnail');
    });
});
