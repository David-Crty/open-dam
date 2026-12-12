import { useEffect, useRef, useState } from 'react';

/**
 * The text of a search box that filters a list on the server: `search` runs with the text once
 * typing pauses, and not for the text the page was loaded with.
 */
export function useSearchParam(initial: string, search: (text: string) => void, delay = 300) {
    const [text, setText] = useState(initial);
    const sent = useRef(initial);
    const latestSearch = useRef(search);

    useEffect(() => {
        latestSearch.current = search;
    }, [search]);

    useEffect(() => {
        if (text.trim() === sent.current.trim()) return;

        const timer = setTimeout(() => {
            sent.current = text;
            latestSearch.current(text.trim());
        }, delay);

        return () => clearTimeout(timer);
    }, [text, delay]);

    return [text, setText] as const;
}
