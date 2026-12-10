use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use laravel::storage::Disk;
use laravel::validation::invalid;
use serde_json::json;

use crate::models::{Asset, Driver, Organization, Permission, S3Credentials, StorageLocation, StorageSettings, User};

#[laravel::input]
#[validate(authorize(Permission::ManageStorage))]
pub struct LocationForm {
    #[validate(required, max_length(255))]
    name: String,
    driver: Driver,
    #[validate(required_if(driver, "local"), max_length(1000))]
    root: Option<String>,
    #[validate(required_if(driver, "s3"), max_length(255))]
    bucket: Option<String>,
    #[validate(max_length(64))]
    region: Option<String>,
    #[validate(url, max_length(1000))]
    endpoint: Option<String>,
    #[serde(default)]
    path_style: bool,
    #[validate(max_length(255))]
    access_key_id: Option<String>,
    #[validate(max_length(255))]
    secret_access_key: Option<String>,
    #[serde(default)]
    is_default: bool,
}

impl LocationForm {
    fn settings(&self) -> StorageSettings {
        match self.driver {
            Driver::Local => StorageSettings {
                root: self.root.clone(),
                ..StorageSettings::default()
            },
            Driver::S3 => StorageSettings {
                bucket: self.bucket.clone(),
                region: self.region.clone(),
                endpoint: self.endpoint.clone(),
                path_style: self.path_style,
                ..StorageSettings::default()
            },
        }
    }

    /// Only super admins may point a location at a directory on the server, which every organization shares.
    fn ensure_allowed_for(&self, user: &User, current: Option<&StorageLocation>) -> laravel::Result<()> {
        let moves_disk =
            current.is_none_or(|current| current.driver != Driver::Local || current.settings.root != self.root);
        if self.driver == Driver::Local && moves_disk && !user.is_super_admin {
            invalid!(driver => "Only super admins can set up local storage. Use an S3 bucket instead.");
        }

        Ok(())
    }

    /// The credentials to save, keeping the current ones when the form leaves the secret blank.
    fn credentials(&self, current: Option<&S3Credentials>) -> Option<S3Credentials> {
        if self.driver != Driver::S3 {
            return None;
        }

        match (&self.access_key_id, &self.secret_access_key) {
            (Some(key), Some(secret)) => Some(S3Credentials {
                access_key_id: key.clone(),
                secret_access_key: secret.clone(),
            }),
            (Some(key), None) => current.map(|current| S3Credentials {
                access_key_id: key.clone(),
                secret_access_key: current.secret_access_key.clone(),
            }),
            _ => None,
        }
    }
}

pub async fn index(user: Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(Permission::ManageStorage, ()).await?;

    let locations = StorageLocation::query()
        .filter(StorageLocation::organization_id.eq(Organization::current_id()?))
        .order_by(StorageLocation::name)
        .get()
        .await?;
    let mut rows = Vec::new();
    for location in locations {
        let assets = Asset::query()
            .filter(Asset::storage_location_id.eq(location.id))
            .count()
            .await?;
        let access_key_id = location
            .credentials
            .as_ref()
            .map(|credentials| credentials.access_key_id.clone());
        rows.push(json!({
            "id": location.id,
            "name": location.name,
            "driver": location.driver,
            "settings": location.settings,
            "is_default": location.is_default,
            "assets_count": assets,
            "access_key_id": access_key_id,
        }));
    }

    Ok(inertia::render("Settings/Storage", props! { locations => rows }))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<LocationForm>,
) -> laravel::Result<Redirect> {
    form.ensure_allowed_for(&user, None)?;
    let organization_id = Organization::current_id()?;

    let mut location = create!(StorageLocation {
        organization_id,
        name: &form.name,
        driver: form.driver,
        settings: form.settings(),
        is_default: false,
    })
    .await?;
    if let Some(credentials) = form.credentials(None) {
        location.update().credentials(credentials).await?;
    }

    if let Err(error) = probe(&location.disk()?).await {
        location.delete().await?;
        invalid!(name => format!("Open DAM couldn't write to this storage: {error}"));
    }

    let has_default = StorageLocation::default_for(organization_id).await?.is_some();
    if form.is_default || !has_default {
        location.make_default().await?;
    }
    inertia::flash("toast", "Storage location added.")?;

    Ok(redirect!(index))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut location: StorageLocation,
    Valid(form): Valid<LocationForm>,
) -> laravel::Result<Redirect> {
    user.authorize(Permission::ManageStorage, &location).await?;
    form.ensure_allowed_for(&user, Some(&location))?;

    let in_use = Asset::query()
        .filter(Asset::storage_location_id.eq(location.id))
        .exists()
        .await?;
    if in_use && form.driver != location.driver {
        invalid!(driver => "Move or delete this location's assets before changing its driver.");
    }

    let credentials = form.credentials(location.credentials.as_deref());
    let mut changes = location
        .update()
        .name(&form.name)
        .driver(form.driver)
        .settings(form.settings());
    changes = match credentials {
        Some(credentials) => changes.credentials(credentials),
        None => changes.credentials(None::<S3Credentials>),
    };
    changes.await?;

    if let Err(error) = probe(&location.disk()?).await {
        invalid!(name => format!("Open DAM couldn't write to this storage: {error}"));
    }

    if form.is_default {
        location.make_default().await?;
    }
    inertia::flash("toast", "Storage location saved.")?;

    Ok(redirect!(index))
}

pub async fn destroy(user: Authenticated<User>, location: StorageLocation) -> laravel::Result<Redirect> {
    user.authorize(Permission::ManageStorage, &location).await?;

    if location.is_default {
        invalid!(location => "Choose another default location before deleting this one.");
    }
    let in_use = Asset::query()
        .filter(Asset::storage_location_id.eq(location.id))
        .exists()
        .await?;
    if in_use {
        invalid!(location => "This location still holds assets.");
    }

    location.delete().await?;
    inertia::flash("toast", "Storage location deleted.")?;

    Ok(redirect!(index))
}

/// Writes and deletes a small file, to check the location works before anything relies on it.
async fn probe(disk: &Disk) -> laravel::Result<()> {
    let path = format!("probes/{}.txt", laravel::str::random(16));
    disk.put(&path, "Open DAM storage check").await?;
    disk.delete(&path).await?;

    Ok(())
}
