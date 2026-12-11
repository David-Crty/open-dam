import { type DragEvent, useState } from 'react';

const ASSET_IDS = 'application/x-open-dam-assets';

/** How a folder or crumb looks while assets are dragged over it. */
export const dropTarget = 'bg-brand-subtle shadow-glow';

export type MoveAssets = (ids: number[], folderId: number | null) => void;

/** Carries asset ids in a drag, showing a count when there are several. */
export function startAssetDrag(event: DragEvent, ids: number[]) {
    event.dataTransfer.setData(ASSET_IDS, JSON.stringify(ids));
    event.dataTransfer.effectAllowed = 'move';
    if (ids.length < 2) return;

    const badge = document.createElement('div');
    badge.textContent = `${ids.length} assets`;
    badge.className =
        'fixed -top-96 left-0 rounded-md bg-primary px-3 py-1.5 text-sm font-medium text-primary-foreground shadow-md';
    document.body.append(badge);
    event.dataTransfer.setDragImage(badge, 0, 0);
    // The browser captures the drag image after dragstart returns, so the badge must outlive it.
    requestAnimationFrame(() => badge.remove());
}

export function isAssetDrag(event: DragEvent) {
    return event.dataTransfer.types.includes(ASSET_IDS);
}

function draggedAssetIds(event: DragEvent): number[] {
    const ids: unknown = JSON.parse(event.dataTransfer.getData(ASSET_IDS) || '[]');
    return Array.isArray(ids) ? ids.filter((id): id is number => typeof id === 'number') : [];
}

/** Makes an element accept dragged assets, moving them into `folderId` (`null` is the library root). */
export function useAssetDropTarget(folderId: number | null, onMove?: MoveAssets) {
    const [over, setOver] = useState(false);
    if (!onMove) return { over: false, handlers: {} };

    return {
        over,
        handlers: {
            onDragOver(event: DragEvent) {
                if (!isAssetDrag(event)) return;
                event.preventDefault();
                event.dataTransfer.dropEffect = 'move';
                setOver(true);
            },
            onDragLeave(event: DragEvent) {
                if (!event.currentTarget.contains(event.relatedTarget as Node | null)) setOver(false);
            },
            onDrop(event: DragEvent) {
                if (!isAssetDrag(event)) return;
                event.preventDefault();
                event.stopPropagation();
                setOver(false);
                const ids = draggedAssetIds(event);
                if (ids.length) onMove(ids, folderId);
            },
        },
    };
}
