use laravel::inertia;
use laravel::prelude::*;

use crate::actions;
use crate::http::handlers::trash;
use crate::models::{Asset, Permission, User};

/// Brings a trashed asset back to its folder, or to the root when its folder is gone.
pub async fn store(user: Authenticated<User>, mut asset: Asset) -> laravel::Result<Redirect> {
    user.authorize(Permission::DeleteAssets, &asset).await?;
    laravel::abort_if(asset.deleted_at.is_none(), 404)?;

    actions::assets::restore(&mut asset).await?;
    inertia::flash("toast", "Restored.")?;

    Ok(redirect!(trash::index))
}
