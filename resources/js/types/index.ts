export type Visibility = 'public' | 'private';
export type AssetKind = 'image' | 'video' | 'audio' | 'document' | 'other';

export type Permission =
    | 'view-assets'
    | 'upload-assets'
    | 'edit-assets'
    | 'delete-assets'
    | 'manage-folders'
    | 'manage-presets'
    | 'share-assets'
    | 'manage-storage'
    | 'manage-members'
    | 'manage-settings'
    | 'fetch-images';

/** What the user may do in the current organization (`administer` is for super admins). */
export type Abilities = Record<
    | 'view_assets'
    | 'upload_assets'
    | 'edit_assets'
    | 'delete_assets'
    | 'manage_folders'
    | 'manage_presets'
    | 'share_assets'
    | 'fetch_images'
    | 'manage_storage'
    | 'manage_members'
    | 'manage_settings'
    | 'administer',
    boolean
>;

export interface OrganizationRef {
    id: number;
    name: string;
}

export interface Auth {
    user: { id: number; name: string; email: string; is_super_admin: boolean };
    role: string | null;
    can: Abilities;
    organization: OrganizationRef;
    organizations: OrganizationRef[];
}

/** A permission as the role and API key forms describe it. */
export interface PermissionInfo {
    name: Permission;
    label: string;
    description: string;
    group: string;
}

export interface RoleSummary {
    id: number;
    name: string;
    built_in: boolean;
    permissions: Permission[];
}

export interface SharedProps {
    name: string;
    auth: Auth | null;
    status: string | null;
    [key: string]: unknown;
}

export interface Folder {
    id: number;
    organization_id?: number;
    parent_id: number | null;
    name: string;
    visibility: Visibility;
    /** Active assets directly inside, in the folder tree only. */
    assets_count?: number;
    created_at?: string;
    updated_at?: string;
}

/** Someone who uploaded assets, as the library's "People" filter lists them. */
export interface Person {
    id: number;
    name: string;
    email: string;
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
    uploaded_by: number | null;
    visibility: Visibility;
    transformable: boolean;
    analyzed: boolean;
    created_at: string;
    updated_at: string;
    deleted_at: string | null;
    /** The path of the folder the asset was in when that folder was deleted. */
    deleted_folder_path: string | null;
    urls: { original: string; thumbnail: string | null; preview: string | null };
}

export interface Preset {
    id: number;
    organization_id: number;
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
