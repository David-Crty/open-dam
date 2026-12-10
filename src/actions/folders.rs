use std::collections::HashMap;

use laravel::db;
use laravel::model::update;

use crate::models::{Asset, Folder};

/// Deletes a folder and its subfolders, moving every asset inside them to the trash. Each asset
/// keeps the path of the folder it was in, since deleting the folder clears its `folder_id`.
pub async fn destroy(folder: Folder) -> laravel::Result<()> {
    let ids = folder.subtree_ids().await?;
    let subtree: HashMap<u64, Folder> = Folder::find_many(ids.clone())
        .await?
        .into_iter()
        .map(|folder| (folder.id, folder))
        .collect();
    let base: Vec<String> = folder
        .ancestry()
        .await?
        .into_iter()
        .map(|ancestor| ancestor.name)
        .collect();

    db::transaction(async |_| {
        for &id in &ids {
            update!(Asset::query().filter(Asset::folder_id.eq(id)) {
                deleted_folder_path: Some(path_in(&subtree, folder.id, id, &base)),
            })
            .await?;
        }
        update!(Asset::query().filter(Asset::folder_id.is_in(ids.clone()) & Asset::is_active()) {
            deleted_at: laravel::now(),
        })
        .await?;

        folder.delete().await
    })
    .await?;

    Ok(())
}

/// The full path of `id`, a folder inside the deleted `root` whose own path is `base`.
fn path_in(subtree: &HashMap<u64, Folder>, root: u64, id: u64, base: &[String]) -> String {
    let mut names = Vec::new();
    let mut current = id;
    while current != root {
        let Some(folder) = subtree.get(&current) else { break };
        names.push(folder.name.as_str());
        let Some(parent) = folder.parent_id else { break };
        current = parent;
    }
    names.reverse();

    base.iter()
        .map(String::as_str)
        .chain(names)
        .collect::<Vec<_>>()
        .join(" / ")
}
