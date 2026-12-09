import '@testing-library/jest-dom/vitest';

import { cleanup } from '@testing-library/react';
import { afterEach, vi } from 'vitest';

// jsdom lacks the browser APIs Radix and the layout reach for; these are enough for them to work.
window.matchMedia ??= (query: string) =>
    ({
        matches: false,
        media: query,
        onchange: null,
        addEventListener: () => {},
        removeEventListener: () => {},
        addListener: () => {},
        removeListener: () => {},
        dispatchEvent: () => false,
    }) as MediaQueryList;

globalThis.ResizeObserver ??= class {
    observe() {}
    unobserve() {}
    disconnect() {}
};

const elementFallbacks: Record<string, () => unknown> = {
    scrollIntoView: () => {},
    hasPointerCapture: () => false,
    releasePointerCapture: () => {},
};
for (const [name, fallback] of Object.entries(elementFallbacks)) {
    if (!(name in Element.prototype)) {
        Object.defineProperty(Element.prototype, name, { value: fallback, configurable: true });
    }
}

afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
    localStorage.clear();
});
