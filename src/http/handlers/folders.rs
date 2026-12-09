use laravel::inertia;
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::{Sometimes, invalid};

use crate::actions;
use crate::config::dam::Dam;
use crate::http::handlers::library;
use crate::models::{Folder, LibraryPolicy, User, Visibility};

#[laravel::input]
#[validate(authorize(LibraryPolicy::edit))]
pub struct NewFolder {
    #[validate(required, max_length(100), not_regex(r"[/\\]"))]
    name: String,
    #[validate(exists(Folder::id))]
    parent_id: Option<u64>,
    visibility: Option<Visibility>,
}

#[laravel::input]
#[validate(authorize(LibraryPolicy::edit))]
pub struct FolderChanges {
    #[validate(required, max_length(100), not_regex(r"[/\\]"))]
    name: Sometimes<String>,
    visibility: Sometimes<Visibility>,
    #[validate(exists(Folder::id))]
    parent_id: Sometimes<Option<u64>>,
}

pub async fn store(Valid(form): Valid<NewFolder>) -> laravel::Result<Redirect> {
    let name = form.name.trim();
    if Folder::name_taken(form.parent_id, name, None).await? {
        invalid!(name => "A folder with this name already exists here.");
    }

    let parent = match form.parent_id {
        Some(id) => Some(Folder::find_or_fail(id).await?),
        None => None,
    };
    let visibility = form.visibility.unwrap_or_else(|| match &parent {
        Some(parent) => parent.visibility,
        None => Dam::current().default_visibility(),
    });

    let folder = create!(Folder {
        parent_id: form.parent_id,
        name,
        visibility,
    })
    .await?;

    Ok(redirect!(library::index).with_query([("folder", folder.id)]))
}

pub async fn update(mut folder: Folder, Valid(form): Valid<FolderChanges>) -> laravel::Result<Redirect> {
    let parent_id = form.parent_id.present().copied().unwrap_or(folder.parent_id);
    let name = form
        .name
        .present()
        .map_or(folder.name.clone(), |name| name.trim().to_owned());

    if let Some(target) = parent_id
        && folder.contains(&Folder::find_or_fail(target).await?).await?
    {
        invalid!(parent_id => "A folder can't move inside itself.");
    }
    if Folder::name_taken(parent_id, &name, Some(folder.id)).await? {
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
    user.authorize(LibraryPolicy::edit, ()).await?;
    let parent_id = folder.parent_id;

    actions::folders::destroy(folder).await?;
    inertia::flash("toast", "Folder deleted. Its assets are in the trash.")?;

    Ok(match parent_id {
        Some(parent_id) => redirect!(library::index).with_query([("folder", parent_id)]),
        None => redirect!(library::index),
    })
}
