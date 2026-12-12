use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::validation::invalid;
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::http::resources::ShareLinkResource;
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

/// Narrows the page to the links that still open, or to the expired ones.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum LinkStatus {
    Active,
    Expired,
}

#[laravel::query]
#[derive(Serialize)]
pub struct ShareLinkFilters {
    pub status: Option<LinkStatus>,
}

pub async fn index(user: Authenticated<User>, Query(filters): Query<ShareLinkFilters>) -> laravel::Result<Page> {
    user.authorize(Permission::ViewAssets, ()).await?;
    let links = ShareLink::query().filter(ShareLink::organization_id.eq(Organization::current_id()?));

    let page = match filters.status {
        Some(LinkStatus::Active) => links.clone().filter(ShareLink::active()),
        Some(LinkStatus::Expired) => links.clone().filter(ShareLink::expired()),
        None => links.clone(),
    }
    .with((ShareLink::asset, ShareLink::folder, ShareLink::creator))
    .order_by(ShareLink::created_at.desc())
    .order_by(ShareLink::id.desc())
    .paginate(50)
    .await?
    .with_query_string();
    let thumbnails = ShareLinkResource::thumbnails(page.items()).await?;
    let active = links.clone().filter(ShareLink::active()).count().await?;
    let expired = links.filter(ShareLink::expired()).count().await?;

    Ok(inertia::render(
        "ShareLinks/Index",
        props! {
            links => page.map(|link| ShareLinkResource::new(link, &thumbnails)),
            filters,
            counts => json!({ "all": active + expired, "active": active, "expired": expired }),
        },
    ))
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
