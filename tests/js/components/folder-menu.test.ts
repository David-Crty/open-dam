import { deleteFolderDescription, folderContents } from '@/components/library/folder-menu';
import type { Folder } from '@/types';

const folder = (id: number, parent_id: number | null, assets_count: number): Folder => ({
    id,
    parent_id,
    name: `Folder ${id}`,
    visibility: 'public',
    assets_count,
});

describe('folder contents', () => {
    it('counts subfolders at any depth and every asset inside them, whatever the tree order', () => {
        const tree = [folder(4, 3, 5), folder(1, null, 2), folder(3, 2, 0), folder(2, 1, 1), folder(5, null, 9)];

        expect(folderContents(tree, 1)).toEqual({ folders: 3, assets: 8 });
        expect(folderContents(tree, 3)).toEqual({ folders: 1, assets: 5 });
        expect(folderContents(tree, 5)).toEqual({ folders: 0, assets: 9 });
    });

    it('describes what deleting takes with it', () => {
        expect(deleteFolderDescription({ folders: 0, assets: 0 })).toBe(
            'The folder is empty, so nothing else is deleted.',
        );
        expect(deleteFolderDescription({ folders: 1, assets: 0 })).toBe('Its subfolder will be deleted too.');
        expect(deleteFolderDescription({ folders: 2, assets: 14 })).toBe(
            'Its 2 subfolders will be deleted too. All 14 assets inside will be deleted as well; you can restore them from the trash until it is emptied.',
        );
    });
});
