use laravel::http::Created;
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::models::{Folder, Organization, OrganizationSettings, Permission, User, Visibility};

#[laravel::input]
#[validate(authorize(Permission::ManageFolders))]
pub struct ApiNewFolder {
    #[validate(required, max_length(100), not_regex(r"[/\\]"))]
    name: String,
    #[validate(exists(Folder::id))]
    parent_id: Option<u64>,
    visibility: Option<Visibility>,
}

pub async fn index(user: Authenticated<User>) -> laravel::Result<Json<Vec<Folder>>> {
    user.authorize(Permission::ViewAssets, ()).await?;

    Ok(Json(
        Folder::query()
            .filter(Folder::organization_id.eq(Organization::current_id()?))
            .order_by(Folder::name)
            .get()
            .await?,
    ))
}

pub async fn store(Valid(form): Valid<ApiNewFolder>) -> laravel::Result<Created<Folder>> {
    let organization_id = Organization::current_id()?;
    let name = form.name.trim();
    let parent = Folder::find_current_optional(form.parent_id).await?;
    if Folder::name_taken(organization_id, form.parent_id, name, None).await? {
        invalid!(name => "A folder with this name already exists here.");
    }

    let visibility = match form.visibility.or(parent.map(|parent| parent.visibility)) {
        Some(visibility) => visibility,
        None => OrganizationSettings::current().await?.default_visibility,
    };

    let folder = create!(Folder {
        organization_id,
        parent_id: form.parent_id,
        name,
        visibility
    })
    .await?;

    Ok(Created(folder))
}
