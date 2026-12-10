use laravel::inertia;
use laravel::prelude::*;

use crate::actions;
use crate::http::handlers::trash;
use crate::models::{Asset, Permission, User};

/// Brings a trashed asset back to its folder, or to the root when its folder is gone.
pub async fn store(user: Authenticated<User>, mut asset: Asset) -> laravel::Result<Redirect> {
    user.authorize(Permission::DeleteAssets, &asset).await?;
    laravel::abort_if(asset.deleted_at.is_none(), 404)?;

    let toast = match actions::assets::restore(&mut asset).await? {
        Some(folder) => format!("Restored to the library root, because its folder “{folder}” was deleted."),
        None => "Restored.".to_owned(),
    };
    inertia::flash("toast", toast)?;

    Ok(redirect!(trash::index))
}
