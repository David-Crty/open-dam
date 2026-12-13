import type { Step } from '@open-dam/url';
import { type CSSProperties, type ImgHTMLAttributes, type ReactNode, useState } from 'react';

import { getOpenDam } from './config';

const WIDTHS = [320, 640, 960, 1280, 1920, 2560];
const PLACEHOLDER_WIDTH = 32;

/** An asset whose URLs the component builds, or a URL a server built and signed, as private assets need. */
type Source =
    | { publicId: string; extension: string; transformation?: string | Step[]; src?: never; srcSet?: never }
    | { src: string; srcSet?: string; publicId?: never; extension?: never; transformation?: never };

export type OpenDamImageProps = Source &
    Omit<ImgHTMLAttributes<HTMLImageElement>, 'src' | 'srcSet' | 'width' | 'height' | 'placeholder'> & {
        alt: string;
        /**
         * The width it shows at, offered twice as wide for sharp screens, or with `sizes` the widest it's offered at.
         * With `height`, it reserves the space the image takes before it arrives.
         */
        width?: number;
        height?: number;
        /** For an image whose width follows the viewport, such as `(min-width: 768px) 50vw, 100vw`. */
        sizes?: string;
        /** The widths an image with `sizes` is offered at. */
        widths?: number[];
        /** Fills its parent, which must have a size, instead of taking its own. */
        fill?: boolean;
        /** Loads right away and first, for the main image of a page. */
        priority?: boolean;
        /** A color shown until the image arrives, such as the asset's dominant color. */
        background?: string | null;
        /** A blurred preview shown until the image arrives: built from the asset, or the URL of a tiny version. */
        blur?: boolean | string;
        /** Shown over the placeholder until the image arrives, such as a spinner. */
        loader?: ReactNode;
        /** Shown instead of the image when it can't be loaded. */
        fallback?: ReactNode;
    };

type Sizing = Pick<OpenDamImageProps, 'width' | 'sizes' | 'widths' | 'blur'>;

const cover: CSSProperties = { position: 'absolute', inset: 0, width: '100%', height: '100%' };

/**
 * An Open DAM image that loads lazily behind a color or a blurred preview, then fades in. Given a public ID, it
 * offers the browser the sizes it may need in a `srcset`.
 */
export function OpenDamImage({
    width,
    height,
    sizes,
    widths = WIDTHS,
    fill = false,
    priority = false,
    background,
    blur,
    loader,
    fallback,
    loading,
    decoding,
    style,
    onLoad,
    onError,
    ...rest
}: OpenDamImageProps) {
    const { src, srcSet, placeholder, image } = sources(rest, { width, sizes, widths, blur });
    const [settled, setSettled] = useState<{ src: string; failed: boolean } | null>(null);
    const loaded = settled?.src === src && !settled.failed;
    const failed = settled?.src === src && settled.failed;
    const settle = (failed: boolean) => setSettled({ src, failed });

    if (failed && fallback !== undefined) return fallback;

    return (
        <span
            style={{
                position: 'relative',
                display: fill ? 'block' : 'inline-block',
                verticalAlign: fill ? undefined : 'top',
                width: fill ? '100%' : undefined,
                height: fill ? '100%' : undefined,
                maxWidth: '100%',
                overflow: placeholder ? 'hidden' : undefined,
                backgroundColor: loaded ? undefined : (background ?? undefined),
            }}
        >
            {placeholder && !loaded && (
                <img
                    src={placeholder}
                    alt=""
                    aria-hidden
                    style={{ ...cover, objectFit: 'cover', filter: 'blur(16px)', transform: 'scale(1.1)' }}
                />
            )}
            <img
                {...image}
                ref={(element) => {
                    if (!loaded && element?.complete && element.naturalWidth > 0) settle(false);
                }}
                src={src}
                srcSet={srcSet}
                sizes={sizes}
                width={width}
                height={height}
                loading={priority ? 'eager' : (loading ?? 'lazy')}
                fetchPriority={priority ? 'high' : image.fetchPriority}
                decoding={decoding ?? 'async'}
                onLoad={(event) => {
                    settle(false);
                    fadeIn(event.currentTarget);
                    onLoad?.(event);
                }}
                onError={(event) => {
                    settle(true);
                    onError?.(event);
                }}
                style={{
                    verticalAlign: 'top',
                    width: fill ? '100%' : undefined,
                    height: fill ? '100%' : undefined,
                    opacity: loaded ? undefined : 0,
                    ...style,
                }}
            />
            {loader && !loaded && (
                <span
                    style={{
                        ...cover,
                        display: 'flex',
                        alignItems: 'center',
                        justifyContent: 'center',
                        pointerEvents: 'none',
                    }}
                >
                    {loader}
                </span>
            )}
        </span>
    );
}

/** Fades a loaded image in with an animation rather than a transition, which would override the page's own. */
function fadeIn(image: HTMLImageElement) {
    if (window.matchMedia?.('(prefers-reduced-motion: reduce)').matches) return;

    image.animate?.([{ opacity: 0 }, { opacity: 1 }], { duration: 200, easing: 'ease-out' });
}

/** The URLs to show, built from the asset or taken as a server signed them, and the image's other attributes. */
function sources(
    source: Source & ImgHTMLAttributes<HTMLImageElement>,
    { width, sizes, widths = WIDTHS, blur }: Sizing,
) {
    if (source.src !== undefined) {
        const { src, srcSet, ...image } = source;
        return { src, srcSet, placeholder: typeof blur === 'string' ? blur : undefined, image };
    }

    const { publicId, extension, transformation = '', ...image } = source;
    const dam = getOpenDam();
    const resized = (size: number) => dam.resizedUrl(publicId, extension, transformation, size);
    const placeholder = blur === true ? resized(PLACEHOLDER_WIDTH) : blur || undefined;

    if (sizes) {
        const offered = width ? [...widths.filter((size) => size < width), width] : widths;
        const srcSet = dam.srcSet(publicId, extension, transformation, offered);
        return { src: resized(Math.max(...offered)), srcSet, placeholder, image };
    }
    if (width) {
        return { src: resized(width), srcSet: `${resized(width)} 1x, ${resized(width * 2)} 2x`, placeholder, image };
    }

    return { src: dam.imageUrl(publicId, extension, transformation), srcSet: undefined, placeholder, image };
}
