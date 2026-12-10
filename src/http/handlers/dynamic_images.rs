use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::json;

use crate::models::{
    Driver, InstanceSettings, Organization, OrganizationSettings, Permission, Preset, StorageLocation, User,
};

/// The Dynamic Image Transformation page: an image from any source, transformed by URL.
pub async fn index(user: Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(Permission::FetchImages, ()).await?;
    let instance = InstanceSettings::current().await?;
    let settings = OrganizationSettings::current().await?;

    let organization_id = Organization::current_id()?;
    let presets = Preset::names_for(organization_id).await?;
    let locations: Vec<_> = StorageLocation::query()
        .filter(StorageLocation::organization_id.eq(organization_id))
        .order_by(StorageLocation::name)
        .get()
        .await?
        .into_iter()
        .map(|location| {
            let description = match location.driver {
                Driver::S3 => format!("S3 · {}", location.settings.bucket.unwrap_or_default()),
                Driver::Local => "Local disk".to_owned(),
            };
            json!({ "id": location.id, "name": location.name, "description": description })
        })
        .collect();

    Ok(inertia::render(
        "DynamicImages/Index",
        props! {
            enabled => settings.dynamic_images,
            allowed => instance.dynamic_images,
            local_root => instance.dynamic_local_root,
            presets,
            locations,
        },
    ))
}
