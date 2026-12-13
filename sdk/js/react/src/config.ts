import { OpenDam } from '@open-dam/url';

let configured: OpenDam | null = null;

/** Sets the Open DAM instance images are built for, such as `https://dam.example.com`. Call it once, before rendering. */
export function configureOpenDam({ url }: { url: string }): void {
    configured = new OpenDam(url);
}

/** The configured instance, to build URLs in your own components. */
export function getOpenDam(): OpenDam {
    if (!configured) {
        throw new Error('Call configureOpenDam({ url }) before building Open DAM URLs from a public ID.');
    }

    return configured;
}
