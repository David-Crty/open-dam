use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::actions;
use crate::http::resources::AssetResources;
use crate::models::{Asset, Organization, OrganizationSettings, Permission, User};

pub async fn index(user: Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(Permission::ViewAssets, ()).await?;

    let page = Asset::query()
        .filter(Asset::organization_id.eq(Organization::current_id()?) & Asset::is_trashed())
        .order_by(Asset::deleted_at.desc())
        .order_by(Asset::id.desc())
        .paginate(48)
        .await?;
    let resources = AssetResources::of(page.items()).await?;
    let assets = page.map(|asset| resources.make(asset));

    Ok(inertia::render(
        "Trash/Index",
        props! { assets, retention_days => OrganizationSettings::current().await?.trash_retention_days },
    ))
}

/// Deletes a trashed asset for good.
pub async fn destroy(user: Authenticated<User>, asset: Asset) -> laravel::Result<Redirect> {
    user.authorize(Permission::DeleteAssets, &asset).await?;
    laravel::abort_if(asset.deleted_at.is_none(), 404)?;

    actions::assets::purge(asset).await?;
    inertia::flash("toast", "Deleted permanently.")?;

    Ok(redirect!(index))
}
