import { useEffect, useState } from 'react';

import { postJson } from '@/lib/http';

export interface TransformationUrl {
    url: string;
    transformation: string;
}

/**
 * Asks the server for the delivery URL of a transformation, waiting until the input settles.
 * The server signs the URL when the asset or the settings need it, so pages never build one.
 */
export function useTransformationUrl<T extends TransformationUrl = TransformationUrl>(
    endpoint: string | null,
    body: Record<string, unknown>,
    delay = 300,
): { result: T | null; error: string | null; loading: boolean } {
    const [result, setResult] = useState<T | null>(null);
    const [error, setError] = useState<string | null>(null);
    const [loading, setLoading] = useState(false);
    const payload = JSON.stringify(body);

    useEffect(() => {
        if (endpoint === null) return;

        let current = true;
        const timer = setTimeout(() => {
            setLoading(true);
            postJson<T>(endpoint, JSON.parse(payload))
                .then((answer) => current && (setResult(answer), setError(null)))
                .catch((failure: Error) => current && setError(failure.message))
                .finally(() => current && setLoading(false));
        }, delay);

        return () => {
            current = false;
            clearTimeout(timer);
        };
    }, [endpoint, payload, delay]);

    return { result, error, loading };
}
