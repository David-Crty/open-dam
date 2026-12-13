# @open-dam/react

`OpenDamImage`, a React image component for Open DAM: it offers the browser the sizes it needs in a
`srcset`, loads lazily behind a color or a blurred preview, then fades in. It's small on purpose, so
it also reads as an example for your own component; the URLs come from `@open-dam/url`. See
[the SDKs' README](../../README.md) for how the packages fit together, and how to run the tests.

Set the instance once, where the app starts:

```tsx
import { configureOpenDam } from '@open-dam/react';

configureOpenDam({ url: 'https://dam.example.com' });
```

Then show assets by public ID. With a `width`, the image is offered at that width and twice it for
sharp screens; with `sizes`, at each of `widths` up to `width`:

```tsx
import { OpenDamImage } from '@open-dam/react';

<OpenDamImage
    publicId="hero-ab12cd"
    extension="jpg"
    transformation={[{ crop: 'fill', aspect_ratio: '16:9', gravity: 'north' }]}
    width={1600}
    height={900}
    sizes="(min-width: 1024px) 50vw, 100vw"
    background="#8a6f4e"
    blur
    loader={<Spinner />}
    alt="Our shop"
/>
```

A browser can't sign URLs, so an asset that needs a signature takes the URL a server signed instead.
Everything else works the same:

```tsx
<OpenDamImage src={asset.urls.preview} width={asset.width} height={asset.height} background={asset.dominant_color} alt={asset.title} />
```

| Prop | Does |
| --- | --- |
| `width`, `height` | Reserve the space before the image arrives; without `sizes`, the width it shows at |
| `sizes`, `widths` | Offer a responsive image at each width (320 to 2560 by default) |
| `fill` | Fill the parent, which must have a size, rather than take its own |
| `priority` | Load right away and first, for the main image of a page (images are lazy otherwise) |
| `background` | A color shown until the image arrives, such as the asset's `dominant_color` |
| `blur` | A blurred preview until it arrives: `true` builds it from the asset, or pass a tiny version's URL |
| `loader` | Shown over the placeholder until the image arrives |
| `fallback` | Shown instead of the image when it can't be loaded |

Other props, such as `className`, `style`, and `onLoad`, go to the `<img>`. The placeholder and the
loader only show when the image has a size before it arrives, from `width` and `height`, `fill`, or
its class.

`getOpenDam()` gives the configured `@open-dam/url` client, to build URLs in components of your own.
