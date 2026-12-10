use laravel::inertia;
use laravel::model::update;
use laravel::prelude::*;

use crate::models::{Asset, Folder, Organization, Permission};

#[laravel::input]
#[validate(authorize(Permission::EditAssets))]
pub struct BatchMove {
    #[validate(required, max_items(500))]
    ids: Vec<u64>,
    #[validate(exists(Folder::id))]
    folder_id: Option<u64>,
}

#[laravel::input]
#[validate(authorize(Permission::DeleteAssets))]
pub struct BatchTrash {
    #[validate(required, max_items(500))]
    ids: Vec<u64>,
}

/// Moves several assets into one folder, or to the root.
pub async fn update(Valid(form): Valid<BatchMove>) -> laravel::Result<Redirect> {
    let folder = Folder::find_current_optional(form.folder_id).await?;
    let moved = update!(active_assets(form.ids)? {
        folder_id: folder.map(|folder| folder.id),
    })
    .await?;
    inertia::flash("toast", format!("Moved {moved} {}.", plural(moved)))?;

    Ok(Redirect::back())
}

/// Moves several assets to the trash.
pub async fn destroy(Valid(form): Valid<BatchTrash>) -> laravel::Result<Redirect> {
    let trashed = update!(active_assets(form.ids)? {
        deleted_at: laravel::now(),
    })
    .await?;
    inertia::flash("toast", format!("Moved {trashed} {} to the trash.", plural(trashed)))?;

    Ok(Redirect::back())
}

fn active_assets(ids: Vec<u64>) -> laravel::Result<laravel::db::Builder<Asset>> {
    Ok(Asset::query()
        .filter(Asset::id.is_in(ids) & Asset::organization_id.eq(Organization::current_id()?) & Asset::is_active()))
}

fn plural(count: u64) -> &'static str {
    if count == 1 { "asset" } else { "assets" }
}
