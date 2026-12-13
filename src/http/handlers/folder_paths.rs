use std::collections::{BTreeMap, HashMap};

use laravel::prelude::*;

use crate::actions;
use crate::models::{Folder, Organization, Permission};

#[laravel::input]
#[validate(authorize(Permission::ManageFolders))]
pub struct FolderPaths {
    #[validate(exists(Folder::id))]
    parent_id: Option<u64>,
    #[validate(required, max_items(1000), each(regex(r"\A[^/\\]{1,100}(/[^/\\]{1,100})*\z")))]
    paths: Vec<String>,
}

/// Lays out a dropped directory: finds or creates the folder at each path (names separated by `/`)
/// inside `parent_id`, and answers with each path's folder id.
pub async fn store(Valid(form): Valid<FolderPaths>) -> laravel::Result<Json<BTreeMap<String, u64>>> {
    let organization_id = Organization::current_id()?;
    let root = Folder::find_current_optional(form.parent_id).await?;
    let mut folders: HashMap<String, Folder> = HashMap::new();

    for path in &form.paths {
        let mut parent = root.clone();
        let mut prefix = String::new();
        for name in path.split('/') {
            if !prefix.is_empty() {
                prefix.push('/');
            }
            prefix.push_str(name);

            let folder = match folders.get(&prefix) {
                Some(folder) => folder.clone(),
                None => actions::folders::find_or_create(organization_id, parent.as_ref(), name).await?,
            };
            folders.insert(prefix.clone(), folder.clone());
            parent = Some(folder);
        }
    }

    Ok(Json(
        form.paths
            .into_iter()
            .map(|path| {
                let id = folders[&path].id;
                (path, id)
            })
            .collect(),
    ))
}
