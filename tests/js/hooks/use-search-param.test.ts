import { act, renderHook } from '@testing-library/react';

import { useSearchParam } from '@/hooks/use-search-param';

function setup(current = '') {
    const search = vi.fn();
    const hook = renderHook(({ current }) => useSearchParam(current, search), { initialProps: { current } });
    const type = (text: string) => act(() => hook.result.current[1](text));
    const wait = (ms: number) =>
        act(() => {
            vi.advanceTimersByTime(ms);
        });
    const pause = () => wait(300);

    return { search, hook, type, wait, pause };
}

describe('useSearchParam', () => {
    beforeEach(() => vi.useFakeTimers());
    afterEach(() => vi.useRealTimers());

    it('searches the trimmed text once typing pauses, and not the text it started with', () => {
        const { search, type, wait, pause } = setup('sun');

        pause();
        expect(search).not.toHaveBeenCalled();

        type('sunset ');
        wait(200);
        type('sunsets ');
        pause();

        expect(search).toHaveBeenCalledExactlyOnceWith('sunsets');
    });

    it('keeps what is typed while the list answers an earlier search', () => {
        const { search, hook, type, pause } = setup();

        type('sun');
        pause();
        type('sunset');
        hook.rerender({ current: 'sun' });

        expect(hook.result.current[0]).toBe('sunset');
        pause();
        expect(search).toHaveBeenLastCalledWith('sunset');
    });

    it('follows a search changed elsewhere without searching again', () => {
        const { search, hook, type, pause } = setup('sun');

        hook.rerender({ current: '' });
        pause();

        expect(hook.result.current[0]).toBe('');
        expect(search).not.toHaveBeenCalled();

        type('');
        pause();
        expect(search).not.toHaveBeenCalled();
    });
});
