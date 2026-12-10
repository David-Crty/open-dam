import { useState } from 'react';

/** The open state of a dialog that opens from its own trigger, or that its parent opens (`open`). */
export function useDialogOpen(open?: boolean, onOpenChange?: (open: boolean) => void) {
    const [own, setOwn] = useState(false);

    return [open ?? own, onOpenChange ?? setOwn] as const;
}
