import { router } from '@inertiajs/react';

/**
 * Keeps pages from showing data from before a change. Inertia keeps prefetched pages (the sidebar
 * prefetches on hover) for 30 seconds and restores Back/Forward pages from history without asking
 * the server, so a change empties the prefetch cache and a restored page reloads its props.
 */
export function keepPagesFresh(): () => void {
    let restoring = false;
    const onPopstate = (event: PopStateEvent) => {
        restoring = event.state !== null;
    };

    window.addEventListener('popstate', onPopstate);
    const stopNavigate = router.on('navigate', () => {
        if (!restoring) return;
        restoring = false;
        router.reload();
    });
    const stopFinish = router.on('finish', (event) => {
        if (event.detail.visit.method !== 'get') forgetPrefetchedPages();
    });

    return () => {
        window.removeEventListener('popstate', onPopstate);
        stopNavigate();
        stopFinish();
    };
}

/** Drops every prefetched page, for changes made outside Inertia visits (uploads, JSON requests). */
export function forgetPrefetchedPages() {
    router.flushAll();
}
