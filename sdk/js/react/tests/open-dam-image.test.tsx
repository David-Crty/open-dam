import { fireEvent, render, screen } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

import { configureOpenDam, OpenDamImage } from '../src';

const media = 'https://dam.example.com/media';

describe('OpenDamImage', () => {
    beforeEach(() => configureOpenDam({ url: 'https://dam.example.com' }));
    afterEach(() => {
        vi.restoreAllMocks();
        vi.unstubAllGlobals();
        Reflect.deleteProperty(HTMLImageElement.prototype, 'animate');
    });

    it('offers an image of a fixed size twice as wide for sharp screens', () => {
        render(<OpenDamImage publicId="hero" extension="jpg" width={400} height={300} alt="Hero" />);
        const image = screen.getByRole('img', { name: 'Hero' });

        expect(image).toHaveAttribute('src', `${media}/c_limit,w_400,f_auto/hero.jpg`);
        expect(image).toHaveAttribute(
            'srcset',
            `${media}/c_limit,w_400,f_auto/hero.jpg 1x, ${media}/c_limit,w_800,f_auto/hero.jpg 2x`,
        );
        expect(image).toHaveAttribute('width', '400');
        expect(image).toHaveAttribute('height', '300');
        expect(image).toHaveAttribute('loading', 'lazy');
    });

    it('offers a responsive image at each width up to its own', () => {
        render(
            <OpenDamImage
                publicId="hero"
                extension="jpg"
                transformation={[{ crop: 'fill', aspect_ratio: '16:9' }]}
                width={1000}
                sizes="100vw"
                widths={[320, 640, 1280]}
                alt="Hero"
            />,
        );
        const image = screen.getByRole('img', { name: 'Hero' });
        const url = (width: number) => `${media}/c_fill,ar_16:9/c_limit,w_${width},f_auto/hero.jpg`;

        expect(image).toHaveAttribute('sizes', '100vw');
        expect(image).toHaveAttribute('src', url(1000));
        expect(image).toHaveAttribute('srcset', `${url(320)} 320w, ${url(640)} 640w, ${url(1000)} 1000w`);
    });

    it('delivers the asset as its transformation makes it without a size', () => {
        render(<OpenDamImage publicId="hero" extension="jpg" transformation="t_card" alt="Hero" />);

        expect(screen.getByRole('img')).toHaveAttribute('src', `${media}/t_card/hero.jpg`);
        expect(screen.getByRole('img')).not.toHaveAttribute('srcset');
    });

    it('takes a URL a server signed as it is', () => {
        const src = `${media}/s--signature--/c_fill,w_400/hero.jpg?expires=1700000000`;
        render(<OpenDamImage src={src} alt="Hero" />);

        expect(screen.getByRole('img')).toHaveAttribute('src', src);
    });

    it('shows the background, a blurred preview, and the loader until the image arrives', () => {
        const { container } = render(
            <OpenDamImage
                publicId="hero"
                extension="jpg"
                width={400}
                height={300}
                background="#336699"
                blur
                loader={<span>Loading</span>}
                alt="Hero"
            />,
        );
        const frame = container.firstElementChild as HTMLElement;
        const image = screen.getByRole('img', { name: 'Hero' });

        expect(frame).toHaveStyle({ backgroundColor: '#336699' });
        expect(container.querySelector('img[aria-hidden]')).toHaveAttribute(
            'src',
            `${media}/c_limit,w_32,f_auto/hero.jpg`,
        );
        expect(screen.getByText('Loading')).toBeInTheDocument();
        expect(image.style.opacity).toBe('0');

        fireEvent.load(image);

        expect(frame.style.backgroundColor).toBe('');
        expect(container.querySelector('img[aria-hidden]')).toBeNull();
        expect(screen.queryByText('Loading')).toBeNull();
        expect(image.style.opacity).toBe('');
    });

    it('blurs a tiny version a server built', () => {
        const { container } = render(
            <OpenDamImage src={`${media}/hero.jpg`} blur={`${media}/w_32/hero.jpg`} alt="Hero" />,
        );

        expect(container.querySelector('img[aria-hidden]')).toHaveAttribute('src', `${media}/w_32/hero.jpg`);
    });

    it('shows the fallback when the image fails', () => {
        render(<OpenDamImage src={`${media}/missing.jpg`} alt="Missing" fallback={<p>No image</p>} />);

        fireEvent.error(screen.getByRole('img'));

        expect(screen.getByText('No image')).toBeInTheDocument();
        expect(screen.queryByRole('img')).toBeNull();
    });

    it('shows an image the browser already has', () => {
        vi.spyOn(HTMLImageElement.prototype, 'complete', 'get').mockReturnValue(true);
        vi.spyOn(HTMLImageElement.prototype, 'naturalWidth', 'get').mockReturnValue(400);

        render(<OpenDamImage src={`${media}/hero.jpg`} alt="Hero" />);

        expect(screen.getByRole('img').style.opacity).toBe('');
    });

    it('loads the main image of a page right away', () => {
        render(<OpenDamImage src={`${media}/hero.jpg`} alt="Hero" priority />);

        expect(screen.getByRole('img')).toHaveAttribute('loading', 'eager');
        expect(screen.getByRole('img')).toHaveAttribute('fetchpriority', 'high');
    });

    it('fills its parent', () => {
        const { container } = render(<OpenDamImage src={`${media}/hero.jpg`} alt="Hero" fill />);

        expect(container.firstElementChild).toHaveStyle({ display: 'block', width: '100%', height: '100%' });
        expect(screen.getByRole('img')).toHaveStyle({ width: '100%', height: '100%' });
    });

    it('fades in with an animation, unless motion is reduced', () => {
        const animate = vi.fn();
        Object.defineProperty(HTMLImageElement.prototype, 'animate', { value: animate, configurable: true });
        const reduced = vi.fn().mockReturnValue({ matches: false });
        vi.stubGlobal('matchMedia', reduced);
        render(<OpenDamImage src={`${media}/hero.jpg`} alt="Hero" />);

        fireEvent.load(screen.getByRole('img'));
        expect(animate).toHaveBeenCalledOnce();
        expect(reduced).toHaveBeenCalledWith('(prefers-reduced-motion: reduce)');

        reduced.mockReturnValue({ matches: true });
        fireEvent.load(screen.getByRole('img'));
        expect(animate).toHaveBeenCalledOnce();
    });

    it('passes other attributes to the image, with their handlers', () => {
        const onLoad = vi.fn();
        render(<OpenDamImage src={`${media}/hero.jpg`} alt="Hero" className="rounded" onLoad={onLoad} />);

        fireEvent.load(screen.getByRole('img'));

        expect(screen.getByRole('img')).toHaveClass('rounded');
        expect(onLoad).toHaveBeenCalledOnce();
    });
});

describe('getOpenDam', () => {
    it('needs configureOpenDam before building URLs from a public ID', async () => {
        vi.resetModules();
        const { getOpenDam } = await import('../src/config');

        expect(() => getOpenDam()).toThrow('configureOpenDam');
    });
});
