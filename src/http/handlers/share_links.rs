use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::validation::invalid;
use serde_json::json;
use std::collections::HashMap;

use crate::http::resources::AssetResources;
use crate::models::{Asset, Folder, Organization, Permission, ShareLink, User};

#[laravel::input]
#[validate(authorize(Permission::ShareAssets))]
pub struct NewShareLink {
    #[validate(required, max_length(255))]
    name: String,
    #[validate(exists(Asset::id))]
    asset_id: Option<u64>,
    #[validate(exists(Folder::id))]
    folder_id: Option<u64>,
    password: Option<Password>,
    #[validate(date, after_today)]
    expires_on: Option<Date>,
    #[serde(default)]
    allow_download: bool,
}

pub async fn index(user: Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(Permission::ViewAssets, ()).await?;

    let links = ShareLink::query()
        .filter(ShareLink::organization_id.eq(Organization::current_id()?))
        .with((ShareLink::asset, ShareLink::folder, ShareLink::creator))
        .latest(ShareLink::created_at)
        .get()
        .await?;
    let assets: Vec<Asset> = links.iter().filter_map(|link| link.asset.as_ref().cloned()).collect();
    let resources = AssetResources::of(&assets).await?;
    let thumbnails: HashMap<u64, Option<String>> = assets
        .into_iter()
        .map(|asset| (asset.id, resources.make(asset).urls.thumbnail))
        .collect();

    let links = links
        .into_iter()
        .map(|link| {
            json!({
                "id": link.id,
                "name": link.name,
                "url": link.url(),
                "target": link.asset.as_ref().map(|asset| asset.title.clone())
                    .or_else(|| link.folder.as_ref().map(|folder| folder.name.clone())),
                "target_type": if link.asset_id.is_some() { "asset" } else { "folder" },
                "asset_id": link.asset_id,
                "folder_id": link.folder_id,
                "target_thumbnail": link.asset_id.and_then(|id| thumbnails.get(&id).cloned().flatten()),
                "creator": link.creator.as_ref().map(|user| user.name.clone()),
                "has_password": link.has_password(),
                "allow_download": link.allow_download,
                "expires_at": link.expires_at,
                "expired": link.is_expired(),
                "view_count": link.view_count,
                "last_viewed_at": link.last_viewed_at,
                "created_at": link.created_at,
            })
        })
        .collect::<Vec<_>>();

    Ok(inertia::render("ShareLinks/Index", props! { links }))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<NewShareLink>,
) -> laravel::Result<Redirect> {
    if form.asset_id.is_some() == form.folder_id.is_some() {
        invalid!(name => "Share either one asset or one folder.");
    }
    let organization_id = Organization::current_id()?;
    if let Some(asset_id) = form.asset_id {
        let asset = Asset::find_or_fail(asset_id).await?;
        laravel::abort_if(asset.organization_id != organization_id, 404)?;
    }
    Folder::find_current_optional(form.folder_id).await?;

    let expires_at = match form.expires_on {
        Some(date) => Some(date.at(23, 59, 59, 0).in_tz("UTC")?.timestamp()),
        None => None,
    };
    let mut create = ShareLink::create()
        .organization_id(organization_id)
        .token(ShareLink::generate_token())
        .name(&form.name)
        .asset_id(form.asset_id)
        .folder_id(form.folder_id)
        .created_by(user.id)
        .allow_download(form.allow_download)
        .expires_at(expires_at);
    if let Some(password) = &form.password {
        create = create.password(password);
    }
    let link = create.await?;
    inertia::flash("share_url", link.url())?;

    Ok(Redirect::back())
}

pub async fn destroy(user: Authenticated<User>, link: ShareLink) -> laravel::Result<Redirect> {
    user.authorize(Permission::ShareAssets, &link).await?;

    link.delete().await?;
    inertia::flash("toast", "The link no longer works.")?;

    Ok(Redirect::back())
}
