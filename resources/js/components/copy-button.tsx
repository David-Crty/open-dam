import { Check, Copy } from 'lucide-react';
import { useState } from 'react';

import { Button } from '@/components/ui/button';

export default function CopyButton({
    value,
    label = 'Copy',
    iconOnly = false,
}: {
    value: string;
    label?: string;
    iconOnly?: boolean;
}) {
    const [copied, setCopied] = useState(false);

    async function copy() {
        await navigator.clipboard.writeText(value);
        setCopied(true);
        setTimeout(() => setCopied(false), 1500);
    }

    if (iconOnly) {
        return (
            <Button
                type="button"
                variant="ghost"
                size="icon-sm"
                aria-label={copied ? 'Copied' : label}
                title={label}
                onClick={copy}
            >
                {copied ? <Check /> : <Copy />}
            </Button>
        );
    }

    return (
        <Button type="button" variant="outline" size="sm" onClick={copy}>
            {copied ? <Check /> : <Copy />}
            {copied ? 'Copied' : label}
        </Button>
    );
}

/** A read-only field with a copy button, for URLs and keys. */
/** Shows a value to copy, or only its last characters when `masked`, as for a secret. */
export function CopyField({ value, masked = false }: { value: string; masked?: boolean }) {
    return (
        <div className="flex items-center gap-2">
            <code className="min-w-0 flex-1 truncate rounded-md border bg-muted px-2 py-1.5 font-mono text-xs">
                {masked ? value.slice(-4).padStart(value.length, '•') : value}
            </code>
            <CopyButton value={value} />
        </div>
    );
}
