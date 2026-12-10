use std::collections::HashMap;

use laravel::db::{self, col};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::{Dates, Timestamp, ToSpan};
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::http::resources::AssetResources;
use crate::models::{Asset, AssetKind, Folder, Organization, OrganizationSettings, Permission, User, Visibility};

#[laravel::query]
pub struct LibraryFilters {
    pub folder: Option<u64>,
    pub q: Option<String>,
    pub kind: Option<AssetKind>,
    pub tag: Option<String>,
    pub uploader: Option<u64>,
    pub modified: Option<Modified>,
}

/// When an asset last changed, as the library's "Modified" filter offers it (days are UTC).
#[derive(Clone, Copy, Debug, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Modified {
    Today,
    PastWeek,
    PastMonth,
    ThisYear,
    LastYear,
}

impl Modified {
    /// The instants the filter covers, from inclusive to exclusive.
    fn range(self) -> laravel::Result<(Timestamp, Option<Timestamp>)> {
        let now = laravel::now();
        let year = now.first_of_year()?.start_of_day()?;

        Ok(match self {
            Self::Today => (now.start_of_day()?.timestamp(), None),
            Self::PastWeek => (now.minus(7.days()).timestamp(), None),
            Self::PastMonth => (now.minus(30.days()).timestamp(), None),
            Self::ThisYear => (year.timestamp(), None),
            Self::LastYear => (year.minus(1.year()).timestamp(), Some(year.timestamp())),
        })
    }
}

/// Someone who uploaded assets to the library, offered by the "People" filter.
#[derive(Serialize)]
pub struct Person {
    pub id: u64,
    pub name: String,
    pub email: String,
}

/// A folder as the sidebar tree and the move dialog list it.
#[derive(Serialize)]
pub struct FolderNode {
    pub id: u64,
    pub parent_id: Option<u64>,
    pub name: String,
    pub visibility: Visibility,
    /// Active assets directly inside the folder, not counting its subfolders.
    pub assets_count: u64,
}

#[laravel::auth::page(home)]
pub async fn index(user: Authenticated<User>, Query(filters): Query<LibraryFilters>) -> laravel::Result<Page> {
    user.authorize(Permission::ViewAssets, ()).await?;
    let organization_id = Organization::current_id()?;
    let folder = Folder::find_current_optional(filters.folder).await?;
    let searching = filters.q.is_some()
        || filters.kind.is_some()
        || filters.tag.is_some()
        || filters.uploader.is_some()
        || filters.modified.is_some();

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
    if let Some(uploader) = filters.uploader {
        query = query.filter(Asset::uploaded_by.eq(uploader));
    }
    if let Some(modified) = filters.modified {
        let (from, until) = modified.range()?;
        query = query.filter(Asset::updated_at.ge(from));
        if let Some(until) = until {
            query = query.filter(Asset::updated_at.lt(until));
        }
    }

    let page = query
        .order_by(Asset::created_at.desc())
        .order_by(Asset::id.desc())
        .paginate(48)
        .await?
        .with_query_string();
    let resources = AssetResources::of(page.items()).await?;
    let assets = page.map(|asset| resources.make(asset));

    let breadcrumbs = match &folder {
        Some(folder) => folder.ancestry().await?,
        None => Vec::new(),
    };
    let folders = Folder::children_of(organization_id, folder.as_ref().map(|folder| folder.id)).await?;
    let tree = folder_tree().await?;
    let settings = OrganizationSettings::current().await?;

    Ok(inertia::render(
        "Library/Index",
        props! {
            folder,
            breadcrumbs,
            folders,
            tree,
            assets,
            filters => json!({
                "q": filters.q,
                "kind": filters.kind,
                "tag": filters.tag,
                "uploader": filters.uploader,
                "modified": filters.modified,
            }),
            people => uploaders(organization_id).await?,
            default_visibility => settings.default_visibility,
            max_upload_mb => settings.max_upload_mb,
        },
    ))
}

/// Everyone who uploaded an asset still in the organization's library, by name.
async fn uploaders(organization_id: u64) -> laravel::Result<Vec<Person>> {
    let uploaded = Asset::query()
        .filter(Asset::organization_id.eq(organization_id) & Asset::is_active())
        .select_column(Asset::uploaded_by);

    Ok(User::query()
        .filter(User::id.is_in(uploaded))
        .order_by(User::name)
        .get()
        .await?
        .into_iter()
        .map(|user| Person {
            id: user.id,
            name: user.name,
            email: user.email,
        })
        .collect())
}

/// The current organization's folders.
pub async fn folder_tree() -> laravel::Result<Vec<FolderNode>> {
    let organization_id = Organization::current_id()?;
    let counts: HashMap<u64, u64> = db::table("assets")
        .select((col("folder_id"), col("*").count()))
        .filter(
            col("organization_id").eq(organization_id) & col("deleted_at").is_null() & col("folder_id").is_not_null(),
        )
        .group_by([col("folder_id")])
        .get::<(u64, u64)>()
        .await?
        .into_iter()
        .collect();

    Ok(Folder::query()
        .filter(Folder::organization_id.eq(organization_id))
        .order_by(Folder::name)
        .get()
        .await?
        .into_iter()
        .map(|folder| FolderNode {
            assets_count: counts.get(&folder.id).copied().unwrap_or_default(),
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
