use laravel::db::Json;
use laravel::http::{Created, UploadedFile};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::Sometimes;
use serde_json::json;

use crate::actions;
use crate::http::handlers::library::{self, folder_tree};
use crate::http::resources::AssetResource;
use crate::models::{Asset, Folder, LibraryPolicy, Preset, ShareLink, StorageLocation, User};

#[laravel::input]
#[validate(authorize(LibraryPolicy::edit))]
pub struct Upload {
    #[validate(required, file)]
    file: UploadedFile,
    #[validate(exists(Folder::id))]
    folder_id: Option<u64>,
}

#[laravel::input(fills = Asset)]
#[validate(authorize(LibraryPolicy::edit))]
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

pub async fn show(_user: Authenticated<User>, asset: Asset) -> laravel::Result<Page> {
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
    let presets = Preset::query().order_by(Preset::name).get().await?;
    let metadata = asset.metadata.clone();
    let location = asset.location().await?.name;

    Ok(inertia::render(
        "Assets/Show",
        props! {
            asset => AssetResource::one(asset).await?,
            metadata,
            uploader,
            location,
            breadcrumbs,
            shares,
            presets,
            tree => folder_tree().await?,
        },
    ))
}

/// Receives one uploaded file. The library uploads files one request at a time to show progress.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<Upload>,
) -> laravel::Result<Created<AssetResource>> {
    let Some(location) = StorageLocation::default_location().await? else {
        laravel::abort!(503, "No storage location is set up for uploads yet.");
    };
    let folder = match form.folder_id {
        Some(id) => Some(Folder::find_or_fail(id).await?),
        None => None,
    };

    let asset = actions::assets::upload(&form.file, folder.as_ref(), &user, &location).await?;

    Ok(Created(AssetResource::one(asset).await?))
}

pub async fn update(mut asset: Asset, Valid(form): Valid<AssetChanges>) -> laravel::Result<Redirect> {
    laravel::abort_if(asset.deleted_at.is_some(), 404)?;

    let mut changes = asset.update().fill(&form);
    if let Some(tags) = form.tags.present() {
        changes = changes.tags(Json(normalize_tags(tags.clone())));
    }
    if let Some(folder_id) = form.folder_id.present() {
        changes = changes.folder_id(*folder_id);
    }
    changes.await?;
    inertia::flash("toast", "Asset saved.")?;

    Ok(Redirect::back())
}

pub async fn destroy(user: Authenticated<User>, mut asset: Asset) -> laravel::Result<Redirect> {
    user.authorize(LibraryPolicy::edit, ()).await?;
    laravel::abort_if(asset.deleted_at.is_some(), 404)?;

    actions::assets::trash(&mut asset).await?;
    inertia::flash("toast", "Moved to the trash.")?;

    Ok(match asset.folder_id {
        Some(folder_id) => redirect!(library::index).with_query([("folder", folder_id)]),
        None => redirect!(library::index),
    })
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
