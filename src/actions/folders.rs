use laravel::model::update;

use crate::models::{Asset, Folder};

/// Deletes a folder and its subfolders, moving every asset inside them to the trash.
pub async fn destroy(folder: Folder) -> laravel::Result<()> {
    let ids = folder.subtree_ids().await?;

    update!(Asset::query().filter(Asset::folder_id.is_in(ids) & Asset::is_active()) {
        deleted_at: laravel::now(),
    })
    .await?;

    folder.delete().await?;

    Ok(())
}
