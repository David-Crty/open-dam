import { http } from '@inertiajs/react';
import { HttpResponseError, type HttpRequestConfig } from '@inertiajs/core';
import { act } from '@testing-library/react';
import { vi } from 'vitest';

const inFlight = new Set<Promise<unknown>>();

type FakeAnswer = { status?: number; body: unknown };

/**
 * Answer the JSON requests `lib/http.ts` sends without a server. Returns the spy, so a test
 * asserts what was sent. An answer given as a promise holds the request until the test
 * resolves it. Statuses of 400 and above fail the request, as Inertia's client does.
 */
export function fakeHttp(answer: (config: HttpRequestConfig) => FakeAnswer | Promise<FakeAnswer>) {
    const request = vi.fn((config: HttpRequestConfig) => {
        const response = Promise.resolve(answer(config)).then(({ status = 200, body }) => {
            const result = { status, data: JSON.stringify(body), headers: {} };
            if (status >= 400) {
                throw new HttpResponseError(`Request failed with status ${status}`, result, config.url);
            }
            return result;
        });

        inFlight.add(response);
        void response.catch(() => {}).finally(() => inFlight.delete(response));

        return response;
    });

    http.setClient({ request });

    return request;
}

export interface SentRequest {
    method: string;
    url: string;
    json: unknown;
}

type FakeHttp = ReturnType<typeof fakeHttp>;

/** The requests a fake answered, in order, with their JSON body parsed. */
export function sentRequests(request: FakeHttp): SentRequest[] {
    return request.mock.calls.map(([config]) => ({
        method: config.method.toLowerCase(),
        url: String(config.url),
        json: typeof config.data === 'string' ? JSON.parse(config.data) : config.data,
    }));
}

export function lastRequest(request: FakeHttp): SentRequest {
    const sent = sentRequests(request).at(-1);
    if (sent === undefined) {
        throw new Error('No request was sent.');
    }
    return sent;
}

/**
 * Let the components handle every fake answer already sent, inside `act`: for a request a page
 * sends on its own (on mount, after a debounce) that the test does not otherwise wait for.
 */
/** Waits out a debounced request (a preview, a search), then lets it answer. */
export async function previewLoaded(): Promise<void> {
    await act(() => new Promise((resolve) => setTimeout(resolve, 350)));
    await settleHttp();
}

export async function settleHttp(): Promise<void> {
    await act(async () => {
        while (inFlight.size > 0) {
            await Promise.allSettled(inFlight);
            await new Promise((resolve) => setTimeout(resolve, 0));
        }
    });
}
