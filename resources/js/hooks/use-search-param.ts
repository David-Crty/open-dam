import { useEffect, useEffectEvent, useState } from 'react';

/**
 * The text of a search box that filters a list on the server, whose search is `current`. `search`
 * runs with the text once typing pauses. When the list's search changes some other way, such as
 * clearing the filters, the box follows it.
 */
export function useSearchParam(current: string, search: (text: string) => void, delay = 300) {
    const [text, setText] = useState(current);
    const [sent, setSent] = useState(current);
    const [seen, setSeen] = useState(current);

    if (current !== seen) {
        setSeen(current);
        if (current !== sent) {
            setSent(current);
            setText(current);
        }
    }

    const send = useEffectEvent((text: string) => {
        setSent(text);
        search(text);
    });

    useEffect(() => {
        const trimmed = text.trim();
        if (trimmed === sent) return;

        const timer = setTimeout(() => send(trimmed), delay);
        return () => clearTimeout(timer);
    }, [text, sent, delay]);

    return [text, setText] as const;
}
