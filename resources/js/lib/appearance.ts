import { useCallback, useEffect, useState } from 'react';

type Appearance = 'light' | 'dark';

function stored(): Appearance | null {
    try {
        const value = localStorage.getItem('appearance');
        return value === 'dark' || value === 'light' ? value : null;
    } catch {
        return null;
    }
}

function current(): Appearance {
    if (typeof window === 'undefined') return 'light';
    return stored() ?? (window.matchMedia('(prefers-color-scheme: dark)').matches ? 'dark' : 'light');
}

export function applyAppearance(appearance: Appearance = current()) {
    if (typeof document === 'undefined') return;
    document.documentElement.classList.toggle('dark', appearance === 'dark');
}

export function useAppearance() {
    const [appearance, setAppearance] = useState<Appearance>(current);

    useEffect(() => applyAppearance(appearance), [appearance]);

    const toggle = useCallback(() => {
        const next = appearance === 'dark' ? 'light' : 'dark';
        try {
            localStorage.setItem('appearance', next);
        } catch {
            // Private windows may refuse storage; the choice then lasts for this page only.
        }
        setAppearance(next);
    }, [appearance]);

    return { appearance, toggle };
}
