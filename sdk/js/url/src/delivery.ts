import { type Step, toTransformationString } from './transformation';

/**
 * Builds the delivery URLs of an Open DAM instance, shaped like
 * `/media/{transformation/}{public_id}.{extension}`. It never signs them: private assets, and
 * transformations when the organization requires signed ones, get their URL from a server that
 * holds the secret.
 */
export class OpenDam {
    private readonly url: string;

    /** For the instance at `url`, such as `https://dam.example.com`. */
    constructor(url: string) {
        this.url = url.replace(/\/+$/, '');
    }

    /**
     * The URL of an asset, transformed by a transformation string or a chain of steps. Public assets
     * need no signature as they are or through presets only, nor with any transformation unless their
     * organization requires signed transformations.
     */
    imageUrl(publicId: string, extension: string, transformation: string | Step[] = ''): string {
        const chain = typeof transformation === 'string' ? transformation : toTransformationString(transformation);
        const file = `${publicId}.${extension}`;

        return `${this.url}/media/${chain ? `${chain}/${file}` : file}`;
    }
}
