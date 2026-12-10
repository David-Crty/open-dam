import { router } from '@inertiajs/react';

import { keepPagesFresh } from '@/lib/freshness';

const fire = (type: string, detail: unknown) => document.dispatchEvent(new CustomEvent(`inertia:${type}`, { detail }));

describe('keeping pages fresh', () => {
    let stop: () => void;
    beforeEach(() => {
        stop = keepPagesFresh();
    });
    afterEach(() => stop());

    it('forgets prefetched pages once something changes, but not after reading', () => {
        const flushAll = vi.spyOn(router, 'flushAll');

        fire('finish', { visit: { method: 'get' } });
        expect(flushAll).not.toHaveBeenCalled();

        fire('finish', { visit: { method: 'delete' } });
        fire('finish', { visit: { method: 'patch' } });
        expect(flushAll).toHaveBeenCalledTimes(2);
    });

    it('reloads a page restored by Back or Forward, and only that one', () => {
        const reload = vi.spyOn(router, 'reload').mockImplementation(() => undefined);

        fire('navigate', { page: {} });
        expect(reload).not.toHaveBeenCalled();

        window.dispatchEvent(new PopStateEvent('popstate', { state: { page: {} } }));
        fire('navigate', { page: {} });
        fire('navigate', { page: {} });
        expect(reload).toHaveBeenCalledTimes(1);
    });

    it('ignores history changes Inertia does not restore, such as a new hash', () => {
        const reload = vi.spyOn(router, 'reload').mockImplementation(() => undefined);

        window.dispatchEvent(new PopStateEvent('popstate', { state: null }));
        fire('navigate', { page: {} });

        expect(reload).not.toHaveBeenCalled();
    });
});
