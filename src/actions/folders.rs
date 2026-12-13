use std::collections::HashMap;

use laravel::db;
use laravel::model::{create, update};

use crate::models::{Asset, Folder, OrganizationSettings};

/// The folder named `name` inside `parent` (the library root when `None`), created with the
/// parent's visibility, or the organization's default at the root, when there isn't one yet.
pub async fn find_or_create(organization_id: u64, parent: Option<&Folder>, name: &str) -> laravel::Result<Folder> {
    let siblings = match parent {
        Some(parent) => Folder::parent_id.eq(parent.id),
        None => Folder::parent_id.is_null(),
    };
    let existing = Folder::query()
        .filter(Folder::organization_id.eq(organization_id) & Folder::name.eq(name) & siblings)
        .first()
        .await?;
    if let Some(folder) = existing {
        return Ok(folder);
    }

    let visibility = match parent {
        Some(parent) => parent.visibility,
        None => OrganizationSettings::current().await?.default_visibility,
    };

    create!(Folder {
        organization_id,
        parent_id: parent.map(|parent| parent.id),
        name,
        visibility,
    })
    .await
}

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
