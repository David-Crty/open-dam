# @open-dam/url

Builds Open DAM delivery URLs and writes the transformations they carry, in the browser or on a
server. It has no dependencies and never signs; see [the SDKs' README](../../README.md) for which URLs
need a server's signature, and how to run the tests.

```ts
import { OpenDam } from '@open-dam/url';

const dam = new OpenDam('https://dam.example.com');

// https://dam.example.com/media/c_fill,w_400,h_300/t_card/hero-ab12cd.jpg
dam.imageUrl('hero-ab12cd', 'jpg', [{ crop: 'fill', width: 400, height: 300 }, { preset: 'card' }]);

// https://dam.example.com/media/t_card/hero-ab12cd.jpg
dam.imageUrl('hero-ab12cd', 'jpg', 't_card');

// https://dam.example.com/media/t_card/c_limit,w_640,f_auto/hero-ab12cd.jpg 640w, …
dam.srcSet('hero-ab12cd', 'jpg', 't_card', [640, 1280]);
```

`resizedUrl` and `srcSet` resize after the transformation, never enlarging, in the format the browser
prefers unless the transformation fixes one. `toTransformationString` writes a chain of steps as the
canonical string the server reads, so equivalent chains give the same URL.
