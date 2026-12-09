import { flattenTree } from '@/components/folder-select';
import type { Folder } from '@/types';

const folder = (id: number, name: string, parent_id: number | null = null): Folder => ({
    id,
    name,
    parent_id,
    visibility: 'public',
});

describe('flattenTree', () => {
    const folders = [folder(1, 'Marketing'), folder(2, 'Campaigns', 1), folder(3, 'Archive'), folder(4, 'Banners', 1)];

    it('lists each folder after its parent, siblings by name, with their depth', () => {
        expect(flattenTree(folders).map(({ folder, depth }) => `${depth}:${folder.name}`)).toEqual([
            '0:Archive',
            '0:Marketing',
            '1:Banners',
            '1:Campaigns',
        ]);
    });

    it('leaves out a folder and everything inside it', () => {
        expect(flattenTree(folders, 1).map(({ folder }) => folder.name)).toEqual(['Archive']);
    });
});
