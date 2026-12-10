use laravel::db::{self, col};
use laravel::model::create;

use crate::actions;
use crate::models::{Asset, Driver, Organization, StorageLocation, StorageSettings};

/// Gives an organization a local storage location of its own when it has none yet.
pub async fn provide_storage(organization: &Organization) -> laravel::Result<()> {
    if StorageLocation::default_for(organization.id).await?.is_some() {
        return Ok(());
    }

    let root = if organization.is_default {
        "storage/app/assets".to_owned()
    } else {
        format!("storage/app/organizations/{}", organization.id)
    };
    create!(StorageLocation {
        organization_id: organization.id,
        name: "Local storage",
        driver: Driver::Local,
        settings: (StorageSettings {
            root: Some(root),
            ..StorageSettings::default()
        }),
        is_default: true,
    })
    .await?;

    Ok(())
}

/// Deletes an organization with its files, assets, folders, storage locations, and memberships.
pub async fn purge(organization_id: u64) -> laravel::Result<()> {
    let assets = Asset::query()
        .filter(Asset::organization_id.eq(organization_id))
        .get()
        .await?;
    for asset in assets {
        actions::assets::purge(asset).await?;
    }

    for table in ["model_has_roles", "model_has_permissions"] {
        db::table(table)
            .filter(col("team_id").eq(organization_id))
            .delete()
            .await?;
    }
    Organization::query()
        .filter(Organization::id.eq(organization_id))
        .delete()
        .await?;

    Ok(())
}
