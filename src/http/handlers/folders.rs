use laravel::inertia;
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::{Sometimes, invalid};

use crate::actions;
use crate::http::handlers::library;
use crate::models::{Folder, Organization, OrganizationSettings, Permission, User, Visibility};

#[laravel::input]
#[validate(authorize(Permission::ManageFolders))]
pub struct NewFolder {
    #[validate(required, max_length(100), not_regex(r"[/\\]"))]
    name: String,
    #[validate(exists(Folder::id))]
    parent_id: Option<u64>,
    visibility: Option<Visibility>,
}

#[laravel::input]
#[validate(authorize(Permission::ManageFolders))]
pub struct FolderChanges {
    #[validate(required, max_length(100), not_regex(r"[/\\]"))]
    name: Sometimes<String>,
    visibility: Sometimes<Visibility>,
    #[validate(exists(Folder::id))]
    parent_id: Sometimes<Option<u64>>,
}

pub async fn store(Valid(form): Valid<NewFolder>) -> laravel::Result<Redirect> {
    let organization_id = Organization::current_id()?;
    let name = form.name.trim();
    let parent = Folder::find_current_optional(form.parent_id).await?;
    if Folder::name_taken(organization_id, form.parent_id, name, None).await? {
        invalid!(name => "A folder with this name already exists here.");
    }

    let visibility = match (form.visibility, &parent) {
        (Some(visibility), _) => visibility,
        (None, Some(parent)) => parent.visibility,
        (None, None) => OrganizationSettings::current().await?.default_visibility,
    };

    let folder = create!(Folder {
        organization_id,
        parent_id: form.parent_id,
        name,
        visibility,
    })
    .await?;

    Ok(redirect!(library::index).with_query([("folder", folder.id)]))
}

pub async fn update(
    user: Authenticated<User>,
    mut folder: Folder,
    Valid(form): Valid<FolderChanges>,
) -> laravel::Result<Redirect> {
    user.authorize(Permission::ManageFolders, &folder).await?;
    let parent_id = form.parent_id.present().copied().unwrap_or(folder.parent_id);
    let name = form
        .name
        .present()
        .map_or(folder.name.clone(), |name| name.trim().to_owned());

    if let Some(target) = Folder::find_current_optional(parent_id).await?
        && folder.contains(&target).await?
    {
        invalid!(parent_id => "A folder can't move inside itself.");
    }
    if Folder::name_taken(folder.organization_id, parent_id, &name, Some(folder.id)).await? {
        invalid!(name => "A folder with this name already exists there.");
    }

    let mut changes = folder.update().name(&name).parent_id(parent_id);
    if let Some(visibility) = form.visibility.present() {
        changes = changes.visibility(*visibility);
    }
    changes.await?;
    inertia::flash("toast", "Folder saved.")?;

    Ok(Redirect::back())
}

pub async fn destroy(user: Authenticated<User>, folder: Folder) -> laravel::Result<Redirect> {
    user.authorize(Permission::ManageFolders, &folder).await?;
    let parent_id = folder.parent_id;

    actions::folders::destroy(folder).await?;
    inertia::flash("toast", "Folder deleted. Its assets are in the trash.")?;

    Ok(match parent_id {
        Some(parent_id) => redirect!(library::index).with_query([("folder", parent_id)]),
        None => redirect!(library::index),
    })
}
