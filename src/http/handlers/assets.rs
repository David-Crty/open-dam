use laravel::db::Json;
use laravel::http::{Created, UploadedFile};
use laravel::inertia::{self, Page, props};
use laravel::pagination::Paginator;
use laravel::prelude::*;
use laravel::validation::Sometimes;
use serde::Serialize;
use serde_json::{Value, json};

use crate::actions;
use crate::http::handlers::library::{self, folder_tree};
use crate::http::resources::AssetResource;
use crate::models::{
    Asset, Folder, Organization, OrganizationSettings, Permission, Preset, ShareLink, StorageLocation, User, Visibility,
};
use crate::support::delivery;

#[laravel::input]
#[validate(authorize(Permission::UploadAssets))]
pub struct Upload {
    #[validate(required, file)]
    file: UploadedFile,
    #[validate(exists(Folder::id))]
    folder_id: Option<u64>,
}

#[laravel::input(fills = Asset)]
#[validate(authorize(Permission::EditAssets))]
pub struct AssetChanges {
    #[validate(required, max_length(255))]
    title: Sometimes<String>,
    #[validate(max_length(1000))]
    alt_text: Sometimes<Option<String>>,
    #[validate(max_length(5000))]
    description: Sometimes<Option<String>>,
    #[fill(skip)]
    #[validate(max_items(30), each(max_length(50)))]
    tags: Sometimes<Vec<String>>,
    #[fill(skip)]
    #[validate(exists(Folder::id))]
    folder_id: Sometimes<Option<u64>>,
}

#[laravel::query]
#[derive(Serialize)]
pub struct PresetSearch {
    pub preset_search: Option<String>,
}

pub async fn show(
    user: Authenticated<User>,
    asset: Asset,
    Query(PresetSearch { preset_search }): Query<PresetSearch>,
) -> laravel::Result<Page> {
    user.authorize(Permission::ViewAssets, &asset).await?;
    laravel::abort_if(asset.deleted_at.is_some(), 404)?;

    let uploader = match asset.uploaded_by {
        Some(id) => User::find(id).await?.map(|user| user.name),
        None => None,
    };
    let breadcrumbs = match asset.folder_id {
        Some(id) => Folder::find_or_fail(id).await?.ancestry().await?,
        None => Vec::new(),
    };
    let shares = ShareLink::query()
        .filter(ShareLink::asset_id.eq(asset.id))
        .latest(ShareLink::created_at)
        .get()
        .await?
        .into_iter()
        .map(|share| {
            json!({
                "id": share.id,
                "name": share.name,
                "url": share.url(),
                "expires_at": share.expires_at,
                "has_password": share.has_password(),
                "allow_download": share.allow_download,
            })
        })
        .collect::<Vec<_>>();
    let visibility = asset.visibility().await?;
    let settings = OrganizationSettings::of(asset.organization_id).await?;
    let presets = preset_links(&asset, visibility, &settings, preset_search.as_deref()).await?;
    let preset_names = Preset::names_for(asset.organization_id).await?;
    let metadata = asset.metadata.clone();
    let location = asset.location().await?.name;
    let path = asset.path.clone();

    Ok(inertia::render(
        "Assets/Show",
        props! {
            asset => AssetResource::new(asset, visibility, &settings),
            metadata,
            uploader,
            location,
            path,
            breadcrumbs,
            shares,
            presets,
            preset_search,
            preset_names,
            tree => folder_tree().await?,
        },
    ))
}

/// A page of the asset's delivery URLs through its organization's presets matching `search`,
/// signed when they must be, or none for files that can't be transformed.
async fn preset_links(
    asset: &Asset,
    visibility: Visibility,
    settings: &OrganizationSettings,
    search: Option<&str>,
) -> laravel::Result<Option<Paginator<Value>>> {
    if !asset.is_transformable() {
        return Ok(None);
    }

    let mut query = Preset::query().filter(Preset::organization_id.eq(asset.organization_id));
    if let Some(search) = search {
        query = query.filter(Preset::matching(search));
    }
    let page = query
        .order_by(Preset::name)
        .paginate(8)
        .page_name("presets")
        .await?
        .with_query_string();

    Ok(Some(page.map(|preset| {
        let transformation = format!("t_{}", preset.name);
        json!({
            "name": preset.name,
            "transformation": preset.transformation,
            "url": delivery::url(&asset.public_id, &asset.extension, &transformation, visibility, settings),
        })
    })))
}

/// Receives one uploaded file. The library uploads files one request at a time to show progress.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<Upload>,
) -> laravel::Result<Created<AssetResource>> {
    let location = upload_location().await?;
    let folder = Folder::find_current_optional(form.folder_id).await?;

    let asset = actions::assets::upload(&form.file, folder.as_ref(), &user, &location).await?;

    Ok(Created(AssetResource::one(asset).await?))
}

pub async fn update(
    user: Authenticated<User>,
    mut asset: Asset,
    Valid(form): Valid<AssetChanges>,
) -> laravel::Result<Redirect> {
    user.authorize(Permission::EditAssets, &asset).await?;
    laravel::abort_if(asset.deleted_at.is_some(), 404)?;

    let mut changes = asset.update().fill(&form);
    if let Some(tags) = form.tags.present() {
        changes = changes.tags(Json(normalize_tags(tags.clone())));
    }
    if let Some(folder_id) = form.folder_id.present() {
        let folder = Folder::find_current_optional(*folder_id).await?;
        changes = changes.folder_id(folder.map(|folder| folder.id));
    }
    changes.await?;
    inertia::flash("toast", "Asset saved.")?;

    Ok(Redirect::back())
}

pub async fn destroy(user: Authenticated<User>, mut asset: Asset) -> laravel::Result<Redirect> {
    user.authorize(Permission::DeleteAssets, &asset).await?;
    laravel::abort_if(asset.deleted_at.is_some(), 404)?;

    actions::assets::trash(&mut asset).await?;
    inertia::flash("toast", "Moved to the trash.")?;

    Ok(match asset.folder_id {
        Some(folder_id) => redirect!(library::index).with_query([("folder", folder_id)]),
        None => redirect!(library::index),
    })
}

/// Where the current organization's uploads go, or a `503` until it has storage.
pub async fn upload_location() -> laravel::Result<StorageLocation> {
    match StorageLocation::default_for(Organization::current_id()?).await? {
        Some(location) => Ok(location),
        None => laravel::abort!(503, "No storage location is set up for uploads yet."),
    }
}

/// Lowercases, trims, and dedupes tags, keeping the order they were given in.
pub fn normalize_tags(tags: Vec<String>) -> Vec<String> {
    let mut normalized: Vec<String> = Vec::new();
    for tag in tags {
        let tag = tag.trim().to_lowercase();
        if !tag.is_empty() && !normalized.contains(&tag) {
            normalized.push(tag);
        }
    }
    normalized
}
