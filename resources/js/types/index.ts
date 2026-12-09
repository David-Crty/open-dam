export type Role = 'admin' | 'editor' | 'viewer';
export type Visibility = 'public' | 'private';
export type AssetKind = 'image' | 'video' | 'audio' | 'document' | 'other';

export interface Auth {
    user: { id: number; name: string; email: string; role: Role };
    can: { edit: boolean; administer: boolean };
}

export interface SharedProps {
    name: string;
    auth: Auth | null;
    status: string | null;
    [key: string]: unknown;
}

export interface Folder {
    id: number;
    parent_id: number | null;
    name: string;
    visibility: Visibility;
    created_at?: string;
    updated_at?: string;
}

export interface Asset {
    id: number;
    public_id: string;
    title: string;
    filename: string;
    alt_text: string | null;
    description: string | null;
    tags: string[];
    kind: AssetKind;
    mime_type: string;
    extension: string;
    size: number;
    width: number | null;
    height: number | null;
    dominant_color: string | null;
    folder_id: number | null;
    visibility: Visibility;
    transformable: boolean;
    analyzed: boolean;
    created_at: string;
    deleted_at: string | null;
    urls: { original: string; thumbnail: string | null; preview: string | null };
}

export interface Preset {
    id: number;
    name: string;
    transformation: string;
    description: string | null;
    created_at: string;
    updated_at: string;
}

export interface PaginationLink {
    url: string | null;
    label: string;
    page?: number | null;
    active: boolean;
}

export interface Paginated<T> {
    data: T[];
    current_page: number;
    last_page: number;
    per_page: number;
    total: number;
    from: number | null;
    to: number | null;
    path: string;
    first_page_url: string;
    last_page_url: string;
    next_page_url: string | null;
    prev_page_url: string | null;
    links: PaginationLink[];
}
