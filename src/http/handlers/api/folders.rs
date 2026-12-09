use laravel::http::Created;
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::config::dam::Dam;
use crate::models::{Folder, LibraryPolicy, User, Visibility};

#[laravel::input]
#[validate(authorize(LibraryPolicy::edit))]
pub struct ApiNewFolder {
    #[validate(required, max_length(100), not_regex(r"[/\\]"))]
    name: String,
    #[validate(exists(Folder::id))]
    parent_id: Option<u64>,
    visibility: Option<Visibility>,
}

pub async fn index(_user: Authenticated<User>) -> laravel::Result<Json<Vec<Folder>>> {
    Ok(Json(Folder::query().order_by(Folder::name).get().await?))
}

pub async fn store(Valid(form): Valid<ApiNewFolder>) -> laravel::Result<Created<Folder>> {
    let name = form.name.trim();
    if Folder::name_taken(form.parent_id, name, None).await? {
        invalid!(name => "A folder with this name already exists here.");
    }

    let parent_visibility = match form.parent_id {
        Some(id) => Some(Folder::find_or_fail(id).await?.visibility),
        None => None,
    };
    let visibility = form
        .visibility
        .or(parent_visibility)
        .unwrap_or_else(|| Dam::current().default_visibility());

    let folder = create!(Folder {
        parent_id: form.parent_id,
        name,
        visibility
    })
    .await?;

    Ok(Created(folder))
}
