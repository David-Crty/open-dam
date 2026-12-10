use laravel::db;
use laravel::model::{model, update};
use laravel::time::Timestamp;
use serde::Serialize;

use crate::models::{Organization, Permission, SuperAdminPolicy, Visibility};

/// The settings super admins choose for the whole server. Organizations work within them.
#[laravel::input]
#[validate(authorize(SuperAdminPolicy::administer))]
#[derive(Clone, Debug, PartialEq, Serialize, db::Json)]
#[serde(default)]
pub struct InstanceSettings {
    /// The largest width or height, in pixels, a transformation may produce.
    #[validate(required, min_value(1), max_value(50_000))]
    pub max_dimension: u32,
    /// The largest file, in megabytes, any organization may let its members upload or fetch.
    #[validate(required, min_value(1), max_value(1_000_000))]
    pub max_upload_mb: u64,
    /// Whether organizations may turn on Dynamic Image Transformation.
    pub dynamic_images: bool,
    /// The server directory that local sources are read from; nothing outside it can be fetched.
    #[validate(required, max_length(1000))]
    pub dynamic_local_root: String,
    /// Lets URL sources reach localhost and private networks, and so the server's internal services.
    pub dynamic_allow_private_urls: bool,
}

impl Default for InstanceSettings {
    fn default() -> Self {
        Self {
            max_dimension: 5000,
            max_upload_mb: 100,
            dynamic_images: false,
            dynamic_local_root: "storage/app/sources".to_owned(),
            dynamic_allow_private_urls: false,
        }
    }
}

impl InstanceSettings {
    /// The settings in effect, read once per request.
    pub async fn current() -> laravel::Result<InstanceSettings> {
        instance_settings().await
    }

    /// The size, in bytes, past which stored files aren't read into memory.
    pub fn max_upload_bytes(&self) -> u64 {
        self.max_upload_mb.saturating_mul(1024 * 1024)
    }

    pub async fn save(self) -> laravel::Result<()> {
        let query = Instance::query();
        update!(query { settings: self }).await?;

        Ok(())
    }
}

/// The server Open DAM runs on: one row, holding the instance settings.
#[model(table = "instance_settings")]
pub struct Instance {
    pub id: u64,
    pub settings: InstanceSettings,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[laravel::once]
async fn instance_settings() -> laravel::Result<InstanceSettings> {
    Ok(Instance::query()
        .first()
        .await?
        .map(|instance| instance.settings)
        .unwrap_or_default())
}

/// How an organization's library behaves, chosen by its members with the `manage-settings` permission.
#[laravel::input]
#[validate(authorize(Permission::ManageSettings))]
#[derive(Clone, Debug, PartialEq, Serialize, db::Json)]
#[serde(default)]
pub struct OrganizationSettings {
    /// The visibility of new top-level folders and of assets at the root.
    pub default_visibility: Visibility,
    /// Whether ad-hoc transformation URLs must carry a signature. Named presets never need one.
    pub signed_transformations: bool,
    /// The largest file, in megabytes, members may upload or fetch, within the instance's limit.
    #[validate(required, min_value(1))]
    pub max_upload_mb: u64,
    /// How many days trashed assets are kept before they are purged.
    #[validate(required, min_value(1), max_value(3650))]
    pub trash_retention_days: u32,
    /// Whether `/media/fetch` serves this organization's Dynamic Image Transformation URLs.
    pub dynamic_images: bool,
    /// The folder of the default storage location that dynamic images are saved in.
    #[validate(required, max_length(255), regex(r"\A[A-Za-z0-9_-]+(/[A-Za-z0-9_-]+)*\z"))]
    pub dynamic_images_path: String,
    /// Dynamic images nobody requested for this many days are deleted, and rendered again when asked.
    #[validate(required, min_value(1), max_value(3650))]
    pub dynamic_images_ttl_days: u32,
}

impl Default for OrganizationSettings {
    fn default() -> Self {
        Self {
            default_visibility: Visibility::Public,
            signed_transformations: false,
            max_upload_mb: 100,
            trash_retention_days: 30,
            dynamic_images: false,
            dynamic_images_path: "dynamic".to_owned(),
            dynamic_images_ttl_days: 30,
        }
    }
}

impl OrganizationSettings {
    /// The settings in effect for an organization, within the instance's limits, read once per request.
    pub async fn of(organization_id: u64) -> laravel::Result<OrganizationSettings> {
        organization_settings(organization_id).await
    }

    /// The settings in effect for the organization the request works in.
    pub async fn current() -> laravel::Result<OrganizationSettings> {
        Self::of(Organization::current_id()?).await
    }

    pub fn max_upload_bytes(&self) -> u64 {
        self.max_upload_mb.saturating_mul(1024 * 1024)
    }

    /// Narrows these settings to what the instance allows.
    pub fn within(mut self, instance: &InstanceSettings) -> Self {
        self.max_upload_mb = self.max_upload_mb.min(instance.max_upload_mb);
        self.dynamic_images &= instance.dynamic_images;
        self
    }
}

#[laravel::once]
async fn organization_settings(organization_id: u64) -> laravel::Result<OrganizationSettings> {
    let organization = Organization::find_or_fail(organization_id).await?;
    let instance = InstanceSettings::current().await?;

    Ok(organization.settings.within(&instance))
}
