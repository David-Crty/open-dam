import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import type { Folder } from '@/types';

const ROOT = 'root';

/** Orders folders depth-first so each one follows its parent, with its depth for indenting. */
export function flattenTree(folders: Folder[], exclude?: number): { folder: Folder; depth: number }[] {
    const children = new Map<number | null, Folder[]>();
    folders.forEach((folder) => {
        const siblings = children.get(folder.parent_id) ?? [];
        siblings.push(folder);
        children.set(folder.parent_id, siblings);
    });

    const ordered: { folder: Folder; depth: number }[] = [];
    const visit = (parent: number | null, depth: number) => {
        (children.get(parent) ?? [])
            .sort((a, b) => a.name.localeCompare(b.name))
            .forEach((folder) => {
                if (folder.id === exclude) return;
                ordered.push({ folder, depth });
                visit(folder.id, depth + 1);
            });
    };
    visit(null, 0);

    return ordered;
}

export default function FolderSelect({
    folders,
    value,
    onChange,
    exclude,
    id,
}: {
    folders: Folder[];
    value: number | null;
    onChange: (folderId: number | null) => void;
    exclude?: number;
    id?: string;
}) {
    return (
        <Select
            value={value === null ? ROOT : String(value)}
            onValueChange={(next) => onChange(next === ROOT ? null : Number(next))}
        >
            <SelectTrigger id={id} className="w-full">
                <SelectValue />
            </SelectTrigger>
            <SelectContent>
                <SelectItem value={ROOT}>Library root</SelectItem>
                {flattenTree(folders, exclude).map(({ folder, depth }) => (
                    <SelectItem key={folder.id} value={String(folder.id)}>
                        <span style={{ paddingLeft: depth * 12 }}>{folder.name}</span>
                    </SelectItem>
                ))}
            </SelectContent>
        </Select>
    );
}
