use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::actions;
use crate::config::dam::Dam;
use crate::http::resources::{AssetResource, Visibilities};
use crate::models::{Asset, Organization, Permission, User};

pub async fn index(user: Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(Permission::ViewAssets, ()).await?;

    let page = Asset::query()
        .filter(Asset::organization_id.eq(Organization::current_id()?) & Asset::is_trashed())
        .order_by(Asset::deleted_at.desc())
        .order_by(Asset::id.desc())
        .paginate(48)
        .await?;
    let visibilities = Visibilities::of(page.items()).await?;
    let assets = page.map(|asset| {
        let visibility = visibilities.get(&asset);
        AssetResource::new(asset, visibility)
    });

    Ok(inertia::render(
        "Trash/Index",
        props! { assets, retention_days => Dam::current().trash_retention_days },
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
