use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Serialize;
use serde_json::json;

use crate::config::dam::Dam;
use crate::http::resources::{AssetResource, Visibilities};
use crate::models::{Asset, AssetKind, Folder, Organization, Permission, User, Visibility};

#[laravel::query]
pub struct LibraryFilters {
    pub folder: Option<u64>,
    pub q: Option<String>,
    pub kind: Option<AssetKind>,
    pub tag: Option<String>,
}

/// A folder as the sidebar tree and the move dialog list it.
#[derive(Serialize)]
pub struct FolderNode {
    pub id: u64,
    pub parent_id: Option<u64>,
    pub name: String,
    pub visibility: Visibility,
}

#[laravel::auth::page(home)]
pub async fn index(user: Authenticated<User>, Query(filters): Query<LibraryFilters>) -> laravel::Result<Page> {
    user.authorize(Permission::ViewAssets, ()).await?;
    let organization_id = Organization::current_id()?;
    let folder = Folder::find_current_optional(filters.folder).await?;
    let searching = filters.q.is_some() || filters.kind.is_some() || filters.tag.is_some();

    let mut query = Asset::query().filter(Asset::organization_id.eq(organization_id) & Asset::is_active());
    query = match (&folder, searching) {
        (Some(folder), true) => query.filter(Asset::folder_id.is_in(folder.subtree_ids().await?)),
        (Some(folder), false) => query.filter(Asset::folder_id.eq(folder.id)),
        (None, true) => query,
        (None, false) => query.filter(Asset::folder_id.is_null()),
    };
    if let Some(search) = &filters.q {
        let pattern = format!("%{}%", escape_like(search));
        query = query
            .filter(Asset::title.like(&pattern) | Asset::filename.like(&pattern) | Asset::public_id.like(&pattern));
    }
    if let Some(kind) = filters.kind {
        query = query.filter(Asset::kind.eq(kind));
    }
    if let Some(tag) = &filters.tag {
        query = query.filter(Asset::tags.json_contains(tag.to_lowercase()));
    }

    let page = query
        .order_by(Asset::created_at.desc())
        .order_by(Asset::id.desc())
        .paginate(48)
        .await?
        .with_query_string();
    let visibilities = Visibilities::of(page.items()).await?;
    let assets = page.map(|asset| {
        let visibility = visibilities.get(&asset);
        AssetResource::new(asset, visibility)
    });

    let breadcrumbs = match &folder {
        Some(folder) => folder.ancestry().await?,
        None => Vec::new(),
    };
    let folders = Folder::children_of(organization_id, folder.as_ref().map(|folder| folder.id)).await?;
    let tree = folder_tree().await?;
    let dam = Dam::current();

    Ok(inertia::render(
        "Library/Index",
        props! {
            folder,
            breadcrumbs,
            folders,
            tree,
            assets,
            filters => json!({ "q": filters.q, "kind": filters.kind, "tag": filters.tag }),
            default_visibility => dam.default_visibility(),
            max_upload_mb => dam.max_upload_mb,
        },
    ))
}

/// The current organization's folders.
pub async fn folder_tree() -> laravel::Result<Vec<FolderNode>> {
    Ok(Folder::query()
        .filter(Folder::organization_id.eq(Organization::current_id()?))
        .order_by(Folder::name)
        .get()
        .await?
        .into_iter()
        .map(|folder| FolderNode {
            id: folder.id,
            parent_id: folder.parent_id,
            name: folder.name,
            visibility: folder.visibility,
        })
        .collect())
}

pub fn escape_like(value: &str) -> String {
    value.replace('\\', "\\\\").replace('%', "\\%").replace('_', "\\_")
}
