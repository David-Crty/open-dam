import { HttpResponseError } from '@inertiajs/core';
import { http, router } from '@inertiajs/react';

interface ErrorPayload {
    message?: string;
    errors?: Record<string, string | string[]>;
}

/** Sends JSON through Inertia's HTTP client, which adds the CSRF token, and returns the JSON answer. */
export async function postJson<T>(url: string, body: unknown): Promise<T> {
    try {
        const response = await http.getClient().request({
            method: 'post',
            url,
            data: body,
            headers: { Accept: 'application/json' },
        });
        return JSON.parse(response.data) as T;
    } catch (error) {
        throw new Error(errorMessage(error));
    }
}

export interface UploadResult<T> {
    ok: boolean;
    data?: T;
    error?: string;
}

/** Uploads one file as a multipart form, reporting progress from 0 to 1. */
export async function uploadFile<T>(
    url: string,
    fields: Record<string, string | Blob>,
    onProgress: (fraction: number) => void,
): Promise<UploadResult<T>> {
    const form = new FormData();
    Object.entries(fields).forEach(([key, value]) => form.append(key, value));

    try {
        const response = await http.getClient().request({
            method: 'post',
            url,
            data: form,
            headers: { Accept: 'application/json' },
            onUploadProgress: (event) => onProgress(event.progress ?? 0),
        });
        // Uploads skip the router, whose visits empty the prefetch cache after changes (lib/freshness.ts).
        router.flushAll();
        return { ok: true, data: JSON.parse(response.data) as T };
    } catch (error) {
        return { ok: false, error: errorMessage(error) };
    }
}

/** The first validation message of a failed request, or its error message. */
function errorMessage(error: unknown): string {
    if (!(error instanceof HttpResponseError)) {
        return 'The connection failed.';
    }

    let payload: ErrorPayload = {};
    try {
        payload = JSON.parse(error.response.data) as ErrorPayload;
    } catch {
        payload = {};
    }

    const first = payload.errors ? Object.values(payload.errors)[0] : undefined;
    const message = Array.isArray(first) ? first[0] : first;

    return message ?? payload.message ?? `Request failed with status ${error.response.status}`;
}
