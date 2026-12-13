# @open-dam/url

Builds Open DAM delivery URLs and writes the transformations they carry, in the browser or on a
server. It has no dependencies and never signs: private assets, and transformations when the
organization requires signed ones, get their URL from a server that holds the secret.

```ts
import { OpenDam } from '@open-dam/url';

const dam = new OpenDam('https://dam.example.com');

// https://dam.example.com/media/c_fill,w_400,h_300/t_card/hero-ab12cd.jpg
dam.imageUrl('hero-ab12cd', 'jpg', [{ crop: 'fill', width: 400, height: 300 }, { preset: 'card' }]);

// https://dam.example.com/media/t_card/hero-ab12cd.jpg
dam.imageUrl('hero-ab12cd', 'jpg', 't_card');
```

`toTransformationString` writes a chain of steps as the canonical string the server reads, so
equivalent chains give the same URL.

Run its tests with `npm test -w @open-dam/url`.
