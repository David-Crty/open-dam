import { App, router } from '@inertiajs/react';
import type { Page, VisitOptions } from '@inertiajs/core';
import { render, type RenderResult } from '@testing-library/react';
import userEvent, { type UserEvent } from '@testing-library/user-event';
import type { ComponentType } from 'react';
import { vi, type MockInstance } from 'vitest';

import type { SharedProps } from '@/types';

interface PageOptions<P> {
    props: P;
    shared: SharedProps;
    url?: string;
    /** Flash data of the visit that rendered the page (a new API key, an invitation link...). */
    flash?: Page['flash'];
    errors?: Record<string, string>;
}

/**
 * Render a page component the way Inertia does (its layout included), from the props of a
 * fixture exported by the Rust feature test. Router visits are spied on, so a test asserts
 * what an interaction sends.
 */
export function renderPage<P extends object>(
    Component: ComponentType<P>,
    { props, shared, url = '/', flash = {}, errors = {} }: PageOptions<P>,
): RenderResult & { user: UserEvent; visit: MockInstance<typeof router.visit> } {
    const visit = vi.spyOn(router, 'visit').mockImplementation(() => undefined);
    vi.spyOn(router, 'reload').mockImplementation(() => undefined);

    const page = {
        component: 'test',
        props: { ...shared, ...props, errors },
        url,
        version: null,
        rescuedProps: [],
        flash,
    } as unknown as Page;

    const user = userEvent.setup();
    const result = render(
        <App
            initialPage={page}
            initialComponent={Component as ComponentType<unknown> as never}
            resolveComponent={() => Component as never}
        />,
    );

    return { ...result, user, visit };
}

/** The callbacks the page passed with its last visit, to play the server's answer (`onSuccess`, `onError`...). */
export function lastVisitOptions(visit: MockInstance<typeof router.visit>): VisitOptions {
    return visit.mock.calls.at(-1)?.[1] ?? {};
}

/** The last Inertia visit a page made (a form submit, a delete...). */
export function lastVisit(visit: MockInstance<typeof router.visit>): {
    url: string;
    method: string | undefined;
    data: Record<string, unknown>;
} {
    const [href, options] = visit.mock.calls.at(-1) ?? [];
    const pair = href && typeof href === 'object' && 'method' in href ? href : undefined;
    const url = typeof href === 'string' ? href : href instanceof URL ? href.toString() : (pair?.url ?? '');

    return {
        url: url.replace(/^https?:\/\/[^/]+/, ''),
        method: options?.method ?? pair?.method,
        data: toPlainData(options?.data),
    };
}

function toPlainData(data: unknown): Record<string, unknown> {
    if (data instanceof FormData) {
        const entries: Record<string, unknown> = {};
        data.forEach((value, key) => {
            entries[key] = value;
        });
        return entries;
    }
    return (data ?? {}) as Record<string, unknown>;
}
