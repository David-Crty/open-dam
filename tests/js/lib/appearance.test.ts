import { act, renderHook } from '@testing-library/react';

import { applyAppearance, useAppearance } from '@/lib/appearance';

describe('appearance', () => {
    afterEach(() => document.documentElement.classList.remove('dark'));

    it('follows the saved choice, and toggles it', () => {
        localStorage.setItem('appearance', 'dark');
        const { result } = renderHook(() => useAppearance());
        expect(result.current.appearance).toBe('dark');
        expect(document.documentElement).toHaveClass('dark');

        act(() => result.current.toggle());

        expect(result.current.appearance).toBe('light');
        expect(localStorage.getItem('appearance')).toBe('light');
        expect(document.documentElement).not.toHaveClass('dark');
    });

    it('does nothing outside a browser, as when Inertia renders on the server', () => {
        vi.stubGlobal('document', undefined);

        expect(() => applyAppearance('dark')).not.toThrow();

        vi.unstubAllGlobals();
    });

    it('falls back to the system preference', () => {
        applyAppearance();

        expect(document.documentElement).not.toHaveClass('dark');
    });
});
