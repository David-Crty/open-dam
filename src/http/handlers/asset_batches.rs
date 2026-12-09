use laravel::inertia;
use laravel::model::update;
use laravel::prelude::*;

use crate::models::{Asset, Folder, LibraryPolicy};

#[laravel::input]
#[validate(authorize(LibraryPolicy::edit))]
pub struct BatchMove {
    #[validate(required, max_items(500))]
    ids: Vec<u64>,
    #[validate(exists(Folder::id))]
    folder_id: Option<u64>,
}

#[laravel::input]
#[validate(authorize(LibraryPolicy::edit))]
pub struct BatchTrash {
    #[validate(required, max_items(500))]
    ids: Vec<u64>,
}

/// Moves several assets into one folder, or to the root.
pub async fn update(Valid(form): Valid<BatchMove>) -> laravel::Result<Redirect> {
    let moved = update!(Asset::query().filter(Asset::id.is_in(form.ids) & Asset::is_active()) {
        folder_id: form.folder_id,
    })
    .await?;
    inertia::flash("toast", format!("Moved {moved} {}.", plural(moved)))?;

    Ok(Redirect::back())
}

/// Moves several assets to the trash.
pub async fn destroy(Valid(form): Valid<BatchTrash>) -> laravel::Result<Redirect> {
    let trashed = update!(Asset::query().filter(Asset::id.is_in(form.ids) & Asset::is_active()) {
        deleted_at: laravel::now(),
    })
    .await?;
    inertia::flash("toast", format!("Moved {trashed} {} to the trash.", plural(trashed)))?;

    Ok(Redirect::back())
}

fn plural(count: u64) -> &'static str {
    if count == 1 { "asset" } else { "assets" }
}
